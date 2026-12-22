use xrf_game_inventory::InventoryWorld;
use xrf_game_movement::{CharacterBody, MovementCamera};
use xrf_game_navigation::{NavigationGrid, NavigationLocation};
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

/// The world as the inventory reads it: bodies' cameras as owners' eyes and the level's AI map as the ground.
pub(crate) struct GameInventoryWorld<'a> {
  pub(crate) bodies: &'a Store<CharacterBody, Online>,
  /// The played level's AI map; `None` for a level without one, whose drops keep the point ahead.
  pub(crate) grid: Option<&'a NavigationGrid>,
}

impl InventoryWorld for GameInventoryWorld<'_> {
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)> {
    let camera: &MovementCamera = self.bodies.get(owner)?.get_camera();

    Some((camera.position, camera.get_forward()))
  }

  fn find_ground(&self, point: Vec3, near: Option<u32>) -> Option<(Vec3, u32)> {
    let ground: NavigationLocation = self.grid?.project_point(point, near)?;

    Some((ground.position, ground.level_vertex))
  }
}
