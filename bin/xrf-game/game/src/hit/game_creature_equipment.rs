use xrf_game_health::CreatureEquipment;
use xrf_game_inventory::{Inventory, InventoryConfig};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// What each creature wears as the inventory places it, for health to weigh its hits by.
pub(crate) struct GameCreatureEquipment<'a> {
  pub(crate) inventory: &'a Inventory,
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
