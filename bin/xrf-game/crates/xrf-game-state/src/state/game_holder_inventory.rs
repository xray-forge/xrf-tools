use xrf_game_inventory::InventoryMut;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_weapons::HolderInventory;

/// What firearms read and change of their holders' inventories, as the inventory places items and makes boxes.
pub(crate) struct GameHolderInventory<'a> {
  pub(crate) inventory: InventoryMut<'a>,
}

impl HolderInventory for GameHolderInventory<'_> {
  fn get_active_item(&self, objects: &ObjectRegistry, holder: ObjectId) -> Option<ObjectId> {
    self.inventory.get().get_active_item(objects, holder)
  }

  fn list_items(&self, objects: &ObjectRegistry, holder: ObjectId) -> Vec<ObjectId> {
    self
      .inventory
      .get()
      .list(objects, holder)
      .into_iter()
      .map(|(item, _)| item)
      .collect()
  }

  fn get_box_size(&self, section: &str) -> Option<u16> {
    self.inventory.items.get(section).and_then(|item| item.box_size)
  }

  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, section: &str) -> Option<ObjectId> {
    self.inventory.give(objects, (holder, section)).ok()
  }
}
