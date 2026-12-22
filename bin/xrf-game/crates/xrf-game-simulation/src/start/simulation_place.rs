use xrf_game_graph::GameVertexId;
use xrf_math::glam::Vec3;

/// Placement for a created object: level position, level node and game vertex, as `alife():create` takes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimulationPlace {
  pub position: Vec3,
  pub level_vertex: Option<u32>,
  pub game_vertex: GameVertexId,
}
