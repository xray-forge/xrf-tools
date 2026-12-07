use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::inventory::inventory_world::InventoryWorld;

/// A world with one owner's eye and flat ground at a fixed height, on vertex 7 wherever it is met.
pub(crate) struct FixtureWorld {
  /// The owner with an eye, its position and forward.
  pub eye: Option<(ObjectId, Vec3, Vec3)>,
  /// The ground's height; `None` for a world with no ground's map.
  pub ground: Option<f32>,
}

impl FixtureWorld {
  /// The vertex the ground answers everywhere.
  pub(crate) const GROUND_VERTEX: u32 = 7;
}

impl InventoryWorld for FixtureWorld {
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)> {
    self
      .eye
      .filter(|(id, _, _)| *id == owner)
      .map(|(_, position, forward)| (position, forward))
  }

  fn find_ground(&self, point: Vec3, _near: Option<u32>) -> Option<(Vec3, u32)> {
    self
      .ground
      .map(|height| (Vec3::new(point.x, height, point.z), Self::GROUND_VERTEX))
  }
}
