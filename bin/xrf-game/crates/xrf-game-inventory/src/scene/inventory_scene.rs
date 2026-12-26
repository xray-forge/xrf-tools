use xrf_game_objects::ObjectRegistry;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::scene::inventory_world::InventoryWorld;

/// Surroundings that the inventory reads to check a change: the registry, the world and the hooks.
#[derive(Clone, Copy)]
pub struct InventoryScene<'a> {
  pub registry: &'a ObjectRegistry,
  pub world: &'a dyn InventoryWorld,
  pub hooks: &'a InventoryHooks,
}
