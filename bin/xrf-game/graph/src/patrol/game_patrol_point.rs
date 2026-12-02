use xrf_math::glam::Vec3;
use xrf_spawn::PatrolPoint;

use crate::id::game_vertex_id::GameVertexId;

/// Patrol point: level position, level node and game vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrolPoint {
  pub name: String,
  pub position: Vec3,
  pub level_vertex: u32,
  pub game_vertex: GameVertexId,
}

impl GamePatrolPoint {
  /// Reads a spawn patrol point.
  pub fn of_spawn(point: &PatrolPoint) -> Self {
    Self {
      name: point.name.clone(),
      position: Vec3::new(point.position.x, point.position.y, point.position.z),
      level_vertex: point.level_vertex_id,
      game_vertex: GameVertexId(point.game_vertex_id),
    }
  }
}
