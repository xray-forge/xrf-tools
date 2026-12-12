use xrf_game_objects::ObjectRegistry;

use crate::hooks::inventory_hooks::InventoryHooks;
use crate::scene::inventory_world::InventoryWorld;

/// What the inventory reads beyond its own rows as it checks a change: the registry, the world's eyes and ground, and
/// the hooks that may refuse it.
#[derive(Clone, Copy)]
pub struct InventoryScene<'a> {
  pub registry: &'a ObjectRegistry,
  pub world: &'a dyn InventoryWorld,
  pub hooks: &'a InventoryHooks,
}
