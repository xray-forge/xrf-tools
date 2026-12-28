use xrf_math::glam::Vec3;

use crate::graph::graph_vertex_id::GraphVertexId;

/// Point of a patrol: level position and graph vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrolPoint {
  pub name: String,
  pub position: Vec3,
  /// Vertex of the world graph, or `None` for a point off the graph.
  pub game_vertex: Option<GraphVertexId>,
}
