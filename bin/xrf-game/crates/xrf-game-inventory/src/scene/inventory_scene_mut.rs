use xrf_game_objects::ObjectRegistry;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_world::InventoryWorld;

/// Surroundings that an inventory command reads and changes: the registry, the world and the hooks.
pub struct InventorySceneMut<'a> {
  pub registry: &'a mut ObjectRegistry,
  pub world: &'a dyn InventoryWorld,
  pub hooks: &'a InventoryHooks,
}

impl InventorySceneMut<'_> {
  /// Returns read access to the same scene.
  pub fn get(&self) -> InventoryScene<'_> {
    InventoryScene {
      registry: self.registry,
      world: self.world,
      hooks: self.hooks,
    }
  }
}
