use xrf_game_inventory::{InventoryGround, InventoryWorld};
use xrf_game_movement::{CharacterBody, MovementCamera};
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::state::level::game_level_state::GameLevelState;

/// The world as the inventory reads it: bodies' cameras as owners' eyes and the level's solid faces as the ground.
/// Objects are no ground, as they come and go under an item, and those standing as obstacles are made only by the next
/// tick after a load.
pub(crate) struct GameInventoryWorld<'a> {
  pub(crate) bodies: &'a Store<CharacterBody, Online>,
  pub(crate) level: &'a GameLevelState,
}

impl GameInventoryWorld<'_> {
  /// Metres under the level's lowest face the ground is looked for, so a face lying there is met.
  const GROUND_MARGIN: f32 = 1.0;
}

impl InventoryWorld for GameInventoryWorld<'_> {
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)> {
    let camera: &MovementCamera = self.bodies.get(owner)?.get_camera();

    Some((camera.position, camera.get_forward()))
  }

  fn is_way_clear(&self, from: Vec3, to: Vec3) -> bool {
    // A way of no length meets nothing, and the ray takes none.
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
