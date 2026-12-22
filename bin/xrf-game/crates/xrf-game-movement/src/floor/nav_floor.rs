use xrf_math::glam::Vec3;

use crate::floor::nav_floor_location::NavFloorLocation;

/// The played level's AI map as movement reads it, which the game answers: the ground of creatures walking by
/// [`crate::MovementMode::NavWalk`], as the physics world is the player's.
pub trait NavFloor {
  /// Walks straight from `from`, stood on node `near` when known, toward `to`, and returns where the walk ends: at
  /// `to`, or short of it where the map leads no further; `None` when `from` is off the map.
  fn walk(&self, from: Vec3, near: Option<u32>, to: Vec3) -> Option<NavFloorLocation>;
}
