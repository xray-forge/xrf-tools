use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::scene::inventory_ground::InventoryGround;
use crate::scene::inventory_world::InventoryWorld;

/// World with one owner's eye, no walls, and flat ground on vertex 7.
pub(crate) struct FixtureWorld {
  /// Owner with an eye, and the eye's position and forward direction.
  pub eye: Option<(ObjectId, Vec3, Vec3)>,
  /// Height of the ground. `None` for a world without ground.
  pub ground: Option<f32>,
}

impl FixtureWorld {
  /// Level vertex of the ground everywhere.
  pub(crate) const GROUND_VERTEX: u32 = 7;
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

  fn find_ground(&self, point: Vec3) -> Option<InventoryGround> {
    let height: f32 = self.ground.filter(|height| *height <= point.y)?;

    Some(InventoryGround {
      position: point.with_y(height),
      level_vertex: Some(Self::GROUND_VERTEX),
    })
  }
}
