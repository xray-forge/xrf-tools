use xray_chunk::{ChunkReader, InMemoryChunkDataSource};
use xray_spawn::{
  GameVertexId, Patrol, PatrolLink, PatrolPoint, SpawnFile, SpawnGraphsChunk, SpawnHeaderChunk, SpawnPatrolsChunk,
  U32Bytes,
};
use xrf_error::{XrfError, XrfResult};
use xrf_game_graph::{
  GamePatrolBuilder, GamePatrolLink, GamePatrolPoint, GamePatrols, GraphEdge, GraphLevel, GraphVertex, GraphVertexId,
  WorldGraph, WorldGraphBuilder,
};
use xrf_game_state::GameSpawn;
use xrf_math::glam::Vec3;

/// Reader of X-Ray's world files into the game's own model.
pub struct WorldImport;

impl WorldImport {
  /// Level node of a patrol point that the level compiler found no ground under.
  const NO_LEVEL_VERTEX: u32 = u32::MAX;

  /// Reads a spawn file: its placed objects, without the unreadable ones, its graph and its patrols.
  ///
  /// # Errors
  ///
  /// Returns an error when the file's chunks do not read, or its graph or patrols contradict themselves.
  pub fn read_spawn(bytes: Vec<u8>) -> XrfResult<GameSpawn> {
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;

    Ok(GameSpawn {
      guid: ChunkReader::find_required_by_id(&chunks, SpawnHeaderChunk::CHUNK_ID)?
        .read_xr::<SpawnHeaderChunk>()?
        .guid,
      placed: SpawnFile::read_objects_from_chunks(&chunks)?,
      graph: Self::create_graph(&SpawnFile::read_graphs_from_chunks(&chunks)?)?,
      patrols: Self::create_patrols(
        &ChunkReader::find_required_by_id(&chunks, SpawnPatrolsChunk::CHUNK_ID)?.read_xr::<SpawnPatrolsChunk>()?,
      )?,
    })
  }

  /// Creates the world graph of a spawn's graph chunk.
  pub(crate) fn create_graph(graphs: &SpawnGraphsChunk) -> XrfResult<WorldGraph> {
    let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

    for level in &graphs.levels {
      builder.add_level(GraphLevel {
        id: level.id,
        name: level.name.clone(),
        section: level.section.clone(),
      });
    }

    for (index, vertex) in (0..).zip(&graphs.vertices) {
      let U32Bytes(first, second, third, fourth) = vertex.vertex_type;

      builder.add_vertex(GraphVertex {
        level: vertex.level_id,
        level_vertex: vertex.level_vertex_id,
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
      level_vertex: (point.level_vertex_id != Self::NO_LEVEL_VERTEX).then_some(point.level_vertex_id),
      game_vertex: (point.game_vertex_id != GameVertexId::NONE)
        .then(|| GraphVertexId::of_index(point.game_vertex_id.0)),
    }
  }
}
