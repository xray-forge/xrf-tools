use xrf_math::glam::Vec3;

use crate::id::game_vertex_id::GameVertexId;

/// Patrol point: level position, level node and game vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrolPoint {
  pub name: String,
  pub position: Vec3,
  pub level_vertex: u32,
  pub game_vertex: GameVertexId,
}
