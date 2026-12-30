use xrf_game_health::CreatureEquipment;
use xrf_game_inventory::{Inventory, InventoryStores};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::state::game_static_data::GameStaticData;

/// What each creature wears in its slots, for weighing hits.
pub(crate) struct GameCreatureEquipment<'a> {
  inventory: Inventory<'a>,
}

impl<'a> GameCreatureEquipment<'a> {
  /// Creates the equipment reader over the inventory rows of `stores` and the configs of `static_data`.
  pub(crate) fn new(static_data: &'a GameStaticData, stores: &'a InventoryStores) -> Self {
    Self {
      inventory: Inventory {
        config: &static_data.inventory,
        items: &static_data.items,
        stores,
      },
    }
  }
}

impl CreatureEquipment for GameCreatureEquipment<'_> {
  fn list_worn(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Vec<ObjectId> {
    self
      .inventory
      .list_worn(objects, wearer)
      .into_iter()
      .map(|worn| worn.item)
      .collect()
  }
}
