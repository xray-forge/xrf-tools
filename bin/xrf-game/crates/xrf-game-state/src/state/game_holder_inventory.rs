use xrf_game_attributes::{AttributeSource, SourcedModifier};
use xrf_game_inventory::InventoryMut;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_weapons::HolderInventory;

/// Weapons' access to the inventories of their holders.
pub(crate) struct GameHolderInventory<'a> {
  pub(crate) inventory: InventoryMut<'a>,
}

impl AttributeSource for GameHolderInventory<'_> {
  fn visit_modifiers(&self, objects: &ObjectRegistry, wearer: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    self.inventory.get().visit_modifiers(objects, wearer, visit);
  }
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

  fn list_fitted(&self, objects: &ObjectRegistry, weapon: ObjectId) -> Vec<ObjectId> {
    self.inventory.get().list_fitted(objects, weapon)
  }

  fn get_box_size(&self, entity: &EntityName) -> Option<u16> {
    self.inventory.items.get(entity).and_then(|item| item.box_size)
  }

  fn give(&mut self, objects: &mut ObjectRegistry, holder: ObjectId, entity: &EntityName) -> Option<ObjectId> {
    self.inventory.give(objects, holder, entity).ok()
  }

  fn use_up(&mut self, objects: &mut ObjectRegistry, item: ObjectId) {
    self.inventory.use_up(objects, item);
  }
}
