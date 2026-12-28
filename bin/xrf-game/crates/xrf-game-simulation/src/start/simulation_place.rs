use xrf_game_graph::GraphVertexId;
use xrf_math::glam::Vec3;

/// Place of a created object: level position, level node and graph vertex, as `alife():create` takes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimulationPlace {
  pub position: Vec3,
  pub level_vertex: Option<u32>,
  pub game_vertex: Option<GraphVertexId>,
}
