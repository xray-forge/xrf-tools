use xrf_math::glam::Vec3;

use crate::graph::graph_vertex_id::GraphVertexId;

/// Point of a patrol: level position, level node and graph vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrolPoint {
  pub name: String,
  pub position: Vec3,
  /// Node of the level's navigation grid, or `None` for a point with no ground under it.
  pub level_vertex: Option<u32>,
  /// Vertex of the world graph, or `None` for a point off the graph.
  pub game_vertex: Option<GraphVertexId>,
}
