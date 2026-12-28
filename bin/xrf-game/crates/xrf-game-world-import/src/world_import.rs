use xray_chunk::{ChunkReader, InMemoryChunkDataSource};
use xray_level::{LevelAiFile, LevelAiGrid, LevelAiNode, LevelAiNodes};
use xray_spawn::{
  GameVertexId, Patrol, PatrolLink, PatrolPoint, SpawnFile, SpawnGraphsChunk, SpawnHeaderChunk, SpawnPatrolsChunk,
  U32Bytes,
};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::{
  GamePatrolBuilder, GamePatrolLink, GamePatrolPoint, GamePatrols, GraphEdge, GraphVertex, GraphVertexId, LevelId,
  WorldGraph, WorldGraphBuilder,
};
use xrf_game_objects::Placements;
use xrf_game_state::GameSpawn;
use xrf_math::glam::{Vec2, Vec3};
use xrf_navigation_mesh::{WalkableCell, WalkableHeightfield};

use crate::placement_import::PlacementImport;
use crate::volume_import::VolumeImport;

/// Reader of X-Ray's world files into the game's own model.
pub struct WorldImport;

impl WorldImport {
  /// Revision of the cells [`Self::read_ai_map`] gives, for the key of a cache of what is built from them. Raise it
  /// when the same map gives other cells.
  pub const AI_MAP_REVISION: u32 = 1;

  /// Reads a spawn file: its placements and their parts, without the objects that do not read, its graph and its
  /// patrols.
  ///
  /// # Errors
  ///
  /// Returns an error when the file's chunks do not read, or its placements, graph or patrols contradict themselves.
  pub fn read_spawn(bytes: Vec<u8>) -> XrfResult<GameSpawn> {
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;

    let graph: WorldGraph = Self::create_graph(&SpawnFile::read_graphs_from_chunks(&chunks)?)?;
    let placements: Placements =
      PlacementImport::create_placements(SpawnFile::read_objects_from_chunks(&chunks)?, &graph)?;

    Ok(GameSpawn {
      guid: ChunkReader::find_required_by_id(&chunks, SpawnHeaderChunk::CHUNK_ID)?
        .read_xr::<SpawnHeaderChunk>()?
        .guid,
      volumes: VolumeImport::create_parts(&placements),
      placements,
      graph,
      patrols: Self::create_patrols(
        &ChunkReader::find_required_by_id(&chunks, SpawnPatrolsChunk::CHUNK_ID)?.read_xr::<SpawnPatrolsChunk>()?,
      )?,
    })
  }

  /// Reads an AI map, `level.ai`: the ground its nodes stand for and the links between them, without cover and light.
  ///
  /// # Errors
  ///
  /// Returns an error when the map does not read, or a node links to one that is not beside it.
  pub fn read_ai_map(bytes: Vec<u8>) -> XrfResult<WalkableHeightfield> {
    let (file, nodes): (LevelAiFile, LevelAiNodes) = LevelAiFile::read_with_nodes_from_bytes(bytes)?;

    Self::create_heightfield(&file, &nodes)
  }

  /// Creates the walkable cells of an AI map's `nodes`, sorted by row where the map sorts them by column.
  fn create_heightfield(file: &LevelAiFile, nodes: &LevelAiNodes) -> XrfResult<WalkableHeightfield> {
    let grid: LevelAiGrid = file.header.get_grid()?;
    let mut cells: Vec<(u32, WalkableCell)> = (0..)
      .zip(nodes.iter_nodes())
      .map(|(index, node)| (index, Self::create_cell(file, &grid, &node)))
      .collect();

    cells.sort_by_key(|(_, cell)| (cell.row, cell.column));

    let mut places: Vec<u32> = vec![0; cells.len()];

    for (place, (index, _)) in (0..).zip(&cells) {
      places[*index as usize] = place;
    }

    let cells: Vec<WalkableCell> = cells
      .into_iter()
      .map(|(_, cell)| WalkableCell {
        links: cell
          .links
          .map(|to| places.get(to as usize).copied().unwrap_or(WalkableCell::NO_LINK)),
        ..cell
      })
      .collect();
    // The grid's own corner is the middle of its first cell.
    let (x, z): (f32, f32) = grid.get_cell_position(0, 0);

    WalkableHeightfield::new(
      Vec2::new(x, z) - Vec2::splat(grid.get_cell_size() / 2.0),
      grid.get_cell_size(),
      cells,
    )
  }

  /// Creates the cell of `node`, its links still to the map's nodes. Both list the four directions in one order.
  fn create_cell(file: &LevelAiFile, grid: &LevelAiGrid, node: &LevelAiNode) -> WalkableCell {
    // Both are parts of a 32-bit cell number.
    let (column, row): (i64, i64) = grid.unpack_cell(node.packed_xz);

    WalkableCell {
      column: column as u32,
      row: row as u32,
      height: file.header.get_node_position(node).y,
      links: node.links,
    }
  }

  /// Creates the world graph of a spawn's graph chunk.
  pub(crate) fn create_graph(graphs: &SpawnGraphsChunk) -> XrfResult<WorldGraph> {
    let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();
    // The file numbers its levels as the configs do, with gaps.
    let mut levels: HashMap<u8, LevelId> = HashMap::new();

    for level in &graphs.levels {
      if levels
        .insert(level.id, builder.add_level(&level.name, &level.section))
        .is_some()
      {
        return Err(XrfError::invalid(format!(
          "Graph level '{}' shares its id {} with another",
          level.name, level.id
        )));
      }
    }

    for (index, vertex) in (0..).zip(&graphs.vertices) {
      let U32Bytes(first, second, third, fourth) = vertex.vertex_type;

      builder.add_vertex(GraphVertex {
        level: *levels.get(&vertex.level_id).ok_or_else(|| {
          XrfError::invalid(format!(
            "Game vertex {index} lies on level {}, which the graph lacks",
            vertex.level_id
          ))
        })?,
        level_point: Vec3::from(&vertex.level_point),
        game_point: Vec3::from(&vertex.game_point),
        kind: [first, second, third, fourth],
      });

      for edge in graphs
        .get_edges(vertex)
        .ok_or_else(|| XrfError::invalid(format!("Game vertex {index}'s edges lie off the edge table")))?
      {
        builder.add_edge(
          GraphVertexId::of_index(index),
          GraphEdge {
            to: GraphVertexId::of_index(edge.game_vertex_id.0),
            distance: edge.distance,
          },
        );
      }
    }

    builder.build()
  }

  /// Creates the patrols of a spawn's patrols chunk.
  pub(crate) fn create_patrols(chunk: &SpawnPatrolsChunk) -> XrfResult<GamePatrols> {
    let mut patrols: GamePatrols = GamePatrols::default();

    for Patrol { name, points, links } in &chunk.patrols {
      let mut patrol: GamePatrolBuilder = GamePatrolBuilder::default();

      for point in points {
        patrol.add_point(Self::create_patrol_point(point));
      }

      for PatrolLink { index, links } in links {
        for (to, weight) in links {
          patrol.add_link(
            *index,
            GamePatrolLink {
              to: *to,
              weight: *weight,
            },
          );
        }
      }

      patrols.add(name.clone(), patrol)?;
    }

    Ok(patrols)
  }

  fn create_patrol_point(point: &PatrolPoint) -> GamePatrolPoint {
    GamePatrolPoint {
      name: point.name.clone(),
      position: Vec3::from(&point.position),
      game_vertex: (point.game_vertex_id != GameVertexId::NONE)
        .then(|| GraphVertexId::of_index(point.game_vertex_id.0)),
    }
  }
}
