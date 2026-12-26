use xrf_game_health::CreatureEquipment;
use xrf_game_inventory::{Inventory, InventoryConfig, InventoryStores};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::state::game_static_data::GameStaticData;

/// Outfit and helmet each creature wears, by its inventory slots, for weighing hits.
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
  fn get_outfit(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId> {
    self
      .inventory
      .get_slot_item(objects, wearer, InventoryConfig::OUTFIT_SLOT)
  }

  fn get_helmet(&self, objects: &ObjectRegistry, wearer: ObjectId) -> Option<ObjectId> {
    self
      .inventory
      .get_slot_item(objects, wearer, InventoryConfig::HELMET_SLOT)
  }
}
