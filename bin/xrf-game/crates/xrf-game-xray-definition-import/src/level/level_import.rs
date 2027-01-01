use xray_spawn::{GraphEdge, GraphVertex, SpawnGraphsChunk, U32Bytes};
use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_game_definition::DefinitionWriter;
use xrf_game_graph::{LevelGraph, LevelGraphEdge, LevelGraphVertex};
use xrf_game_state::LevelDefinition;
use xrf_math::glam::Vec3;

use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::xray_spawn::XraySpawn;
use crate::level::imported_level::ImportedLevel;
use crate::level::imported_levels::ImportedLevels;
use crate::level::level_graph_file::LevelGraphFile;
use crate::level::level_vertex::LevelVertex;

/// Import of the levels of a spawn. The graph of the whole game is parted into one for each level, and an edge from a
/// level to another becomes a link of the level it leaves.
///
/// X-Ray's cross tables, which map a level's nodes to vertices, are not kept: the game finds a vertex by position.
pub(crate) struct LevelImport<'a> {
  graph: &'a SpawnGraphsChunk,
  names: HashMap<u8, String>,
  /// Every vertex of the graph, in its order.
  vertices: Vec<LevelVertex<'a>>,
}

impl<'a> LevelImport<'a> {
  /// Directory of the files, two for each level, and of a directory for what is read with the level.
  pub(crate) const DIRECTORY: &'static str = "levels";

  /// Returns the path of the definition file `file` of those read with the level `name`.
  pub(crate) fn get_path(name: &str, file: &str) -> String {
    format!("{}/{name}/{file}.ltx", Self::DIRECTORY)
  }

  /// Returns the level that the file at `path` is read with, if any.
  pub(crate) fn find_level(path: &str) -> Option<&str> {
    path
      .strip_prefix(Self::DIRECTORY)?
      .strip_prefix('/')?
      .split_once('/')
      .map(|(level, _)| level)
  }

  /// Reads each level of `spawn` into its definition and the file of its graph.
  ///
  /// # Errors
  ///
  /// Returns an error when the graph contradicts itself, or two levels share an id or a name.
  pub(crate) fn read_all(spawn: &'a XraySpawn, notes: &mut Vec<DefinitionImportNote>) -> XrfResult<ImportedLevels> {
    let graph: &SpawnGraphsChunk = &spawn.graph;
    let names: HashMap<u8, String> = spawn.list_level_names();
    let mut counts: HashMap<u8, u32> = HashMap::new();
    let mut vertices: Vec<LevelVertex<'a>> = Vec::with_capacity(graph.vertices.len());

    for (index, vertex) in graph.vertices.iter().enumerate() {
      if !names.contains_key(&vertex.level_id) {
        return Err(XrfError::invalid(format!(
          "game vertex {index} lies on level {}, which the graph lacks",
          vertex.level_id
        )));
      }

      let count: &mut u32 = counts.entry(vertex.level_id).or_default();

      vertices.push(LevelVertex { vertex, place: *count });
      *count += 1;
    }

    let import: Self = Self { graph, names, vertices };
    let mut texts: BTreeMap<&str, DefinitionText> = BTreeMap::new();
    let mut graphs: Vec<LevelGraphFile> = Vec::new();

    for level in &graph.levels {
      let name: &str = &import.names[&level.id];
      let ImportedLevel { definition, graph } = import.read_level(level.id, name, Vec3::from(&level.offset), notes)?;
      let text: DefinitionText = DefinitionText::of_definitions(
        format!("{}/{name}.ltx", Self::DIRECTORY),
        &BTreeMap::from([(name, definition)]),
      );

      if texts.insert(name, text).is_some() {
        return Err(XrfError::invalid(format!(
          "the graph has two levels '{name}', or two of the id {}",
          level.id
        )));
      }

      graphs.push(LevelGraphFile {
        path: LevelGraphFile::get_path(name),
        bytes: graph.encode()?,
        vertices: graph.vertices.len(),
      });
    }

    Ok(ImportedLevels {
      texts: texts.into_values().collect(),
      graphs,
    })
  }

  /// Reads the level `id`, called `name`, whose origin X-Ray puts at `offset` of its game space.
  ///
  /// # Errors
  ///
  /// Returns an error when an edge of the level leads off the graph.
  fn read_level(
    &self,
    id: u8,
    name: &str,
    offset: Vec3,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> XrfResult<ImportedLevel> {
    let mut definition: DefinitionWriter = DefinitionWriter::new::<LevelDefinition>();
    let mut graph: LevelGraph = LevelGraph::default();
    let mut links: u32 = 0;
    let mut displaced: usize = 0;

    definition.write("offset", ConfigVector::of(offset));

    for (index, LevelVertex { vertex, .. }) in (0..).zip(&self.vertices) {
      if vertex.level_id != id {
        continue;
      }

      let U32Bytes(first, second, third, fourth) = vertex.vertex_type;
      let position: Vec3 = Vec3::from(&vertex.level_point);
      let mut edges: Vec<LevelGraphEdge> = Vec::new();

      for edge in self.list_edges(index, vertex)? {
        let target: LevelVertex<'_> = self.find_target(index, edge)?;

        if target.vertex.level_id == id {
          edges.push(LevelGraphEdge {
            to: target.place,
            distance: edge.distance,
          });
        } else {
          links += 1;
          self.write_link(&mut definition, links, position, target.vertex, edge.distance);
        }
      }

      if Vec3::from(&vertex.game_point) != position + offset {
        displaced += 1;
      }

      graph.vertices.push(LevelGraphVertex {
        position,
        kind: [first, second, third, fourth],
        edges,
      });
    }

    if displaced > 0 {
      notes.push(DefinitionImportNote::of_section(
        &format!("level {name}"),
        &format!("has {displaced} vertices off its offset in the game's space, and they are put back on it"),
      ));
    }

    Ok(ImportedLevel {
      definition: definition.finish(),
      graph,
    })
  }

  /// Writes the link `number` of a level, from `position` on it to the vertex `target` of another.
  fn write_link(
    &self,
    definition: &mut DefinitionWriter,
    number: u32,
    position: Vec3,
    target: &GraphVertex,
    distance: f32,
  ) {
    let path: String = format!("links.{number}");

    definition.write(&format!("{path}.position"), ConfigVector::of(position));
    definition.write(&format!("{path}.level"), &self.names[&target.level_id]);
    definition.write(
      &format!("{path}.arrival"),
      ConfigVector::of(Vec3::from(&target.level_point)),
    );
    definition.write(&format!("{path}.distance"), distance.to_string());
  }

  /// Returns the edges out of `vertex`, the one at `index`.
  fn list_edges(&self, index: u32, vertex: &GraphVertex) -> XrfResult<&'a [GraphEdge]> {
    self
      .graph
      .get_edges(vertex)
      .ok_or_else(|| XrfError::invalid(format!("game vertex {index}'s edges lie off the edge table")))
  }

  /// Returns the vertex that `edge` leads to from the one at `from`.
  fn find_target(&self, from: u32, edge: &GraphEdge) -> XrfResult<LevelVertex<'a>> {
    let to: usize = edge.game_vertex_id.get_index();

    self.vertices.get(to).copied().ok_or_else(|| {
      XrfError::invalid(format!(
        "game vertex {from} has an edge to vertex {to}, which the graph lacks"
      ))
    })
  }
}
