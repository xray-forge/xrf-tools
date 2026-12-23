use xrf_math::glam::Vec3;

use crate::floor::nav_floor_location::NavFloorLocation;

/// The played level's AI map as movement reads it, which the game answers: the ground of creatures walking by
/// [`crate::MovementMode::NavWalk`], as the physics world is the player's, and what tells the node under everybody.
pub trait NavFloor: Sync {
  /// Walks straight from `from`, stood on node `near` when known, toward `to`, and returns where the walk ends: at
  /// `to`, or short of it where the map leads no further; `None` when `from` is off the map.
  fn walk(&self, from: Vec3, near: Option<u32>, to: Vec3) -> Option<NavFloorLocation>;

  /// Returns the ground of the map that `feet` moved by the physics world stand on; `None` further over or under it
  /// than a walk leads.
  fn find_standing(&self, feet: Vec3) -> Option<NavFloorLocation>;

  /// Returns where a creature that landed on `feet` stands on the map; `None` where it landed off it.
  fn find_landing(&self, feet: Vec3) -> Option<NavFloorLocation>;

  /// Returns the middles of the map's cells within `reach` metres beside `feet` that one standing there may jump down
  /// to, the nearest first.
  fn find_below(&self, feet: Vec3, reach: f32) -> Vec<NavFloorLocation>;
}
