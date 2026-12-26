use xrf_math::glam::Vec3;

use crate::floor::nav_floor_location::NavFloorLocation;

/// AI map of the played level as movement reads it, implemented by the game.
///
/// It is the ground of creatures in [`crate::MovementMode::NavWalk`] and gives the node under every creature.
pub trait NavFloor: Sync {
  /// Walks straight from `from` toward `to` and returns the end of the walk, short of `to` where the map ends.
  ///
  /// `near` is the node under `from` when known. Returns `None` when `from` is off the map.
  fn walk(&self, from: Vec3, near: Option<u32>, to: Vec3) -> Option<NavFloorLocation>;

  /// Returns the map's ground under `feet` moved by the physics world, or `None` when they are further over or under it
  /// than a walk leads.
  fn find_standing(&self, feet: Vec3) -> Option<NavFloorLocation>;

  /// Returns the place on the map of a creature landed on `feet`, or `None` off the map.
  fn find_landing(&self, feet: Vec3) -> Option<NavFloorLocation>;

  /// Returns the centres of the map's cells within `reach` metres beside `feet` that a creature may jump down to, the
  /// nearest first.
  fn find_below(&self, feet: Vec3, reach: f32) -> Vec<NavFloorLocation>;
}
