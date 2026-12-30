use xrf_game_inventory::InventoryMut;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_weapons::HolderInventory;

/// Firearms' access to the inventories of their holders.
pub(crate) struct GameHolderInventory<'a> {
  pub(crate) inventory: InventoryMut<'a>,
}

impl HolderInventory for GameHolderInventory<'_> {
  fn get_active_item(&self, objects: &ObjectRegistry, holder: ObjectId) -> Option<ObjectId> {
    self.inventory.get().get_active_item(objects, holder)
  }

  fn list_ready(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId> {
    self
      .inventory
      .get()
      .list_ready(objects, holder)
      .into_iter()
      .map(|(item, _)| item)
      .collect()
  }

  fn get_box_size(&self, entity: &EntityName) -> Option<u16> {
    self.inventory.items.get(entity).and_then(|item| item.box_size)
  }

  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, entity: &EntityName) -> Option<ObjectId> {
    self.inventory.give(objects, holder, entity).ok()
  }
}
