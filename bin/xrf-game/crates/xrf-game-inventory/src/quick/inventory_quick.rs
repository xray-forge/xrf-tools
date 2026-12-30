use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::quick::quick_slots::QuickSlots;

impl<'a> Inventory<'a> {
  /// Returns the entity in quick slot `slot` of `owner`, numbered from 1.
  ///
  /// # Errors
  ///
  /// Refuses an unknown quick slot and an empty one.
  pub fn get_quick_entity(self, owner: ObjectId, slot: u8) -> Result<&'a EntityName, InventoryRefusal> {
    QuickSlots::find_index(slot).ok_or(InventoryRefusal::NoQuickSlot)?;

    self
      .stores
      .quick
      .get(owner)
      .and_then(|slots| slots.get(slot))
      .ok_or(InventoryRefusal::QuickSlotEmpty)
  }

  /// Returns the item that quick slot `slot` of `owner` uses (`CInventory::GetAny`).
  ///
  /// It is the first item of the entity with a use left (`Useful`) in a slot that is not drawn, such as a belt, else
  /// in the pack, in the order they were filled. What stands ready for the hand never counts.
  ///
  /// # Errors
  ///
  /// Refuses an owner without an inventory, an unknown quick slot, an empty one, and an entity without a usable item
  /// there.
  pub fn find_quick_item(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slot: u8,
  ) -> Result<ObjectId, InventoryRefusal> {
    self.require_inventory(registry, owner)?;

    let entity: &EntityName = self.get_quick_entity(owner, slot)?;

    self
      .list_ready(registry, owner)
      .into_iter()
      .filter(|(_, place)| !self.is_drawn(*place))
      .map(|(item, _)| item)
      .find(|item| {
        registry
          .get_records()
          .get(*item)
          .is_some_and(|record| record.entity == *entity)
          && self.get_uses_left(registry, *item) > 0
      })
      .ok_or(InventoryRefusal::NoneCarried)
  }

  /// Returns how many items of `entity` the `owner` has ready, in every place. The HUD shows it on a quick slot
  /// (`dwfGetSameItemCount`).
  pub fn count_items(self, registry: &ObjectRegistry, owner: ObjectId, entity: &EntityName) -> usize {
    self
      .list_ready(registry, owner)
      .into_iter()
      .filter(|(item, _)| {
        registry
          .get_records()
          .get(*item)
          .is_some_and(|record| record.entity == *entity)
      })
      .count()
  }
}
