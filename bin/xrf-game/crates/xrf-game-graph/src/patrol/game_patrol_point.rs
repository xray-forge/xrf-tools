use xrf_math::glam::Vec3;
use xrf_spawn::PatrolPoint;

use crate::id::game_vertex_id::GameVertexId;

/// Point of a patrol: level position, level node and game vertex.
#[derive(Clone, Debug, PartialEq)]
pub struct GamePatrolPoint {
  pub name: String,
  pub position: Vec3,
  /// Node of the level's AI map, or `None` when the level compiler found no ground under the point.
  pub level_vertex: Option<u32>,
  pub game_vertex: GameVertexId,
}

impl GamePatrolPoint {
  /// Level node that a spawn gives a point off the AI map.
  const NO_VERTEX: u32 = u32::MAX;

  /// Reads a spawn patrol point.
  pub fn of_spawn(point: &PatrolPoint) -> Self {
    Self {
      name: point.name.clone(),
      position: Vec3::new(point.position.x, point.position.y, point.position.z),
      level_vertex: (point.level_vertex_id != Self::NO_VERTEX).then_some(point.level_vertex_id),
      game_vertex: GameVertexId(point.game_vertex_id),
    }
  }
}
