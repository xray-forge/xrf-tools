use xrf_game_objects::ObjectRegistry;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::scene::inventory_scene::InventoryScene;
use crate::scene::inventory_world::InventoryWorld;

/// What an inventory command changes and reads beyond the inventory's own rows: the registry, which says who holds
/// what, the world's eyes and ground, and the hooks that may refuse it.
pub struct InventorySceneMut<'a> {
  pub registry: &'a mut ObjectRegistry,
  pub world: &'a dyn InventoryWorld,
  pub hooks: &'a InventoryHooks,
}

impl InventorySceneMut<'_> {
  /// A read of the same scene.
  pub fn get(&self) -> InventoryScene<'_> {
    InventoryScene {
      registry: self.registry,
      world: self.world,
      hooks: self.hooks,
    }
  }
}
