use xrf_game_inventory::InventoryWorld;
use xrf_game_movement::{CharacterBody, MovementCamera};
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::state::level::game_level_state::GameLevelState;

/// World as the inventory reads it: bodies' cameras are the owners' eyes, and only the level's solid faces stand in
/// the way.
pub(crate) struct GameInventoryWorld<'a> {
  pub(crate) bodies: &'a Store<CharacterBody, Online>,
  pub(crate) level: &'a GameLevelState,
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
}
