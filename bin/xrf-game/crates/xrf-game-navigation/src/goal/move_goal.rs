use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;

/// Place a goal source sends a creature to, and how it goes there (Unreal `FAIMoveRequest`).
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct MoveGoal {
  /// Engine-space position to reach, or the nearest to it on the goal's node.
  pub position: Vec3,
  /// Node of the level's grid to reach, which tells the floor, X-Ray's `level_vertex_id`; `None` when only the position
  /// is known.
  pub level_vertex: Option<u32>,
  /// Speed in m/s.
  pub speed: f32,
  /// Metres from the position within which it is reached.
  pub acceptance_radius: f32,
  /// Whether the creature slows down to stand there rather than walk through (Unity `autoBraking`).
  pub is_stop: bool,
}

impl MoveGoal {
  /// Metres within which a patrol point is reached (`CPatrolPathManager`).
  pub const ACCEPTANCE_RADIUS: f32 = 0.1;

  /// Returns the ground of `grid` at which the goal is reached: on its node, else the nearest ground, or `None` with
  /// none near.
  pub(crate) fn locate(&self, grid: &NavigationGrid) -> Option<NavigationLocation> {
    self
      .level_vertex
      .and_then(|node| grid.find_nearest_on_node(node, self.position))
      .or_else(|| grid.find_nearest(self.position))
  }
}
