use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

use crate::navigation::navigation_grid::NavigationGrid;
use crate::navigation::navigation_location::NavigationLocation;

/// A place a goal source sends a creature to, and how it goes there (Unreal `FAIMoveRequest`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub struct MoveGoal {
  /// Engine-space position to reach, or the nearest to it on its node.
  pub position: Vec3,
  /// Node of the level's grid to reach, which tells its floor; `None` where only the position is known. xray16:
  /// `level_vertex_id`.
  pub level_vertex: Option<u32>,
  /// Speed to move at in metres a second.
  pub speed: f32,
  /// Distance from the position within which it is reached, in metres.
  pub acceptance_radius: f32,
  /// Whether the creature slows down to stand there, not walks through on its way further (Unity `autoBraking`).
  pub is_stop: bool,
}

impl MoveGoal {
  /// Distance within which a patrol point is reached (`CPatrolPathManager`).
  pub const ACCEPTANCE_RADIUS: f32 = 0.1;

  /// Returns where on the ground of `grid` the goal is reached: on its node or, where it names none the grid holds, at
  /// the nearest ground; `None` with none near.
  pub(crate) fn locate(&self, grid: &NavigationGrid) -> Option<NavigationLocation> {
    self
      .level_vertex
      .and_then(|node| grid.find_nearest_on_node(node, self.position))
      .or_else(|| grid.find_nearest(self.position))
  }
}
