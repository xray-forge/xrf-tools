use xrf_game_graph::GraphVertexId;
use xrf_math::glam::Vec3;

/// Place of a created object: level position and graph vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimulationPlace {
  pub position: Vec3,
  pub game_vertex: Option<GraphVertexId>,
}
