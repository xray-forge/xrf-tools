use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::XrfResult;

use crate::data::alife::alife_object::AlifeObject;
use crate::data::graph::game_vertex_id::GameVertexId;
use crate::data::graph::graph_header::GraphHeader;
use crate::data::graph::graph_level::GraphLevel;
use crate::data::graph::graph_vertex::GraphVertex;

/// Levels and vertices of a game graph, read without its edges, points and cross tables. They map a game vertex to its
/// level.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GraphVertexLevels {
  pub levels: Vec<GraphLevel>,
  /// Game vertices, indexed by id.
  pub vertices: Vec<GraphVertex>,
}

impl GraphVertexLevels {
  /// Reads the graph's header, levels and vertices, leaving the rest of the chunk unread.
  ///
  /// # Errors
  ///
  /// Returns an error when any of them cannot be read.
  pub(crate) fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let header: GraphHeader = reader.read_xr()?;

    let mut levels: Vec<GraphLevel> = reader.reserve_declared(
      header.levels_count.into(),
      GraphLevel::MIN_SERIALIZED_SIZE,
      "graph levels",
    )?;

    for _ in 0..header.levels_count {
      levels.push(reader.read_xr()?);
    }

    let mut vertices: Vec<GraphVertex> = reader.reserve_declared(
      header.vertices_count.into(),
      GraphVertex::MIN_SERIALIZED_SIZE,
      "graph vertices",
    )?;

    for _ in 0..header.vertices_count {
      vertices.push(reader.read_xr()?);
    }

    Ok(Self { levels, vertices })
  }

  /// Returns the level of an object's game vertex; `None` for a graph point, which has no vertex, or a vertex missing
  /// from the graph.
  pub(crate) fn get_object_level(&self, object: &AlifeObject) -> Option<&GraphLevel> {
    self.get_level(object.inherited.get_abstract()?.game_vertex_id)
  }

  /// Returns the level of a game vertex, or `None` when the graph lacks the vertex or its level.
  pub(crate) fn get_level(&self, game_vertex_id: GameVertexId) -> Option<&GraphLevel> {
    let id: u8 = self.vertices.get(game_vertex_id.get_index())?.level_id;

    self.levels.iter().find(|level| level.id == id)
  }
}

#[cfg(test)]
mod tests {
  use uuid::uuid;
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
  use xrf_error::XrfResult;
  use xrf_math::Vector3d;

  use crate::chunks::spawn_graphs_chunk::SpawnGraphsChunk;
  use crate::data::graph::game_vertex_id::GameVertexId;
  use crate::data::graph::graph_header::GraphHeader;
  use crate::data::graph::graph_level::GraphLevel;
  use crate::data::graph::graph_vertex::GraphVertex;
  use crate::data::graph::level_view::graph_vertex_levels::GraphVertexLevels;

  fn new_level(id: u8, name: &str) -> GraphLevel {
    GraphLevel {
      id,
      name: String::from(name),
      section: String::from(name),
      guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
      offset: Vector3d::new(0.0, 0.0, 0.0),
    }
  }

  fn new_vertex(level_id: u8, x: f32) -> GraphVertex {
    GraphVertex {
      level_point: Vector3d::new(x, 1.0, -x),
      game_point: Vector3d::new(0.0, 0.0, 0.0),
      level_id,
      level_vertex_id: 0,
      vertex_type: (0, 0, 0, 0).into(),
      edges_offset: 0,
      level_points_offset: 0,
      edges_count: 0,
      level_points_count: 0,
    }
  }

  #[test]
  fn names_the_level_of_each_vertex_by_its_id_not_its_place() -> XrfResult {
    let graphs: SpawnGraphsChunk = SpawnGraphsChunk {
      header: GraphHeader {
        version: 10,
        vertices_count: 3,
        edges_count: 0,
        points_count: 0,
        guid: uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7"),
        levels_count: 2,
      },
      levels: vec![new_level(118, "pripyat"), new_level(108, "zaton")],
      vertices: vec![new_vertex(108, 10.0), new_vertex(118, 20.0), new_vertex(7, 30.0)],
      edges: vec![],
      points: vec![],
      cross_tables: vec![],
    };
    let mut writer: ChunkWriter = ChunkWriter::new();

    graphs.write(&mut writer)?;

    let bytes: Vec<u8> = writer.flush_chunk_into_buffer(SpawnGraphsChunk::CHUNK_ID)?;
    let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_vec(bytes)?
      .read_child_by_index(0)
      .expect("the graph chunk to exist");
    let levels: GraphVertexLevels = GraphVertexLevels::read(&mut reader)?;

    assert_eq!(levels.vertices, graphs.vertices);
    assert_eq!(
      levels.get_level(GameVertexId(0)).map(|it| it.name.as_str()),
      Some("zaton")
    );
    assert_eq!(
      levels.get_level(GameVertexId(1)).map(|it| it.name.as_str()),
      Some("pripyat")
    );
    assert_eq!(levels.get_level(GameVertexId(2)), None);
    assert_eq!(levels.get_level(GameVertexId(3)), None);

    Ok(())
  }
}
