use xrf_game_inventory::{InventoryGround, InventoryWorld};
use xrf_game_movement::{CharacterBody, MovementCamera};
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::state::level::game_level_state::GameLevelState;

/// World as the inventory reads it: bodies' cameras are the owners' eyes, and the level's solid faces are the ground.
///
/// Objects are no ground, because they can go away under an item, and after a load their obstacles exist only from the
/// next tick.
pub(crate) struct GameInventoryWorld<'a> {
  pub(crate) bodies: &'a Store<CharacterBody, Online>,
  pub(crate) level: &'a GameLevelState,
}

impl GameInventoryWorld<'_> {
  /// Distance in metres to search for ground below the level's lowest face, so a face at that height is still hit.
  const GROUND_MARGIN: f32 = 1.0;
}

impl InventoryWorld for GameInventoryWorld<'_> {
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)> {
    let camera: &MovementCamera = self.bodies.get(owner)?.get_camera();

    Some((camera.position, camera.get_forward()))
  }

  fn is_way_clear(&self, from: Vec3, to: Vec3) -> bool {
    // The ray refuses zero length, and such a way is always clear.
    from == to || matches!(self.level.physics.cast_solid_ray(from, to - from), Ok(None))
  }

  fn find_ground(&self, point: Vec3) -> Option<InventoryGround> {
    let depth: f32 = point.y - self.level.physics.get_level_bounds()?.min.y + Self::GROUND_MARGIN;

    if depth <= 0.0 {
      return None;
    }

    let fall: f32 = self
      .level
      .physics
      .cast_solid_ray(point, Vec3::NEG_Y * depth)
      .ok()
      .flatten()?;
    let position: Vec3 = point - Vec3::Y * fall;

    Some(InventoryGround {
      position,
      level_vertex: self
        .level
        .navigation_grid
        .as_ref()
        .and_then(|grid| grid.find_standing(position, None))
        .map(|ground| ground.level_vertex),
    })
  }
}
