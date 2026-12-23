use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::scene::inventory_ground::InventoryGround;
use crate::scene::inventory_world::InventoryWorld;

/// A world with one owner's eye, no walls and flat ground at a fixed height, on vertex 7 wherever it is met.
pub(crate) struct FixtureWorld {
  /// The owner with an eye, its position and forward.
  pub eye: Option<(ObjectId, Vec3, Vec3)>,
  /// The ground's height; `None` for a world with none.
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
