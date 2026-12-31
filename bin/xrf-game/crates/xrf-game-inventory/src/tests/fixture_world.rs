use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::scene::inventory_world::InventoryWorld;

/// World with one owner's eye and no walls.
pub(crate) struct FixtureWorld {
  /// Owner with an eye, and the eye's position and forward direction.
  pub eye: Option<(ObjectId, Vec3, Vec3)>,
}

impl InventoryWorld for FixtureWorld {
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)> {
    self
      .eye
      .filter(|(id, _, _)| *id == owner)
      .map(|(_, position, forward)| (position, forward))
  }

  fn is_way_clear(&self, _from: Vec3, _to: Vec3) -> bool {
    true
  }
}
