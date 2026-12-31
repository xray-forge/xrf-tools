use xrf_math::Vector3d;

use crate::data::graph::game_vertex_id::GameVertexId;

/// Destination of a level changer as xrAI fills it in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlifeBuiltDestination {
  pub game_vertex_id: GameVertexId,
  pub level_vertex_id: u32,
  pub position: Vector3d,
  pub direction: Vector3d,
}
