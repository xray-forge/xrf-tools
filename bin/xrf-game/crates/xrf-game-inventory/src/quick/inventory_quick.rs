use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_place::ItemPlace;
use crate::quick::quick_slots::QuickSlots;

impl<'a> Inventory<'a> {
  /// Returns the section `owner`'s quick slot `slot`, numbered from 1, names.
  ///
  /// # Errors
  ///
  /// Refuses a slot that is not and an empty slot.
  pub fn get_quick_section(self, owner: ObjectId, slot: u8) -> Result<&'a str, InventoryRefusal> {
    QuickSlots::find_index(slot).ok_or(InventoryRefusal::NoQuickSlot)?;

    self
      .stores
      .quick
      .get(owner)
      .and_then(|slots| slots.get(slot))
      .ok_or(InventoryRefusal::QuickSlotEmpty)
  }

  /// Returns the item `owner`'s quick slot `slot` uses, as `CInventory::GetAny` finds it: the first of its section
  /// with a use left (`Useful`) on the belt, else in the ruck, each in the order filled; never one in a slot.
  ///
  /// # Errors
  ///
  /// Refuses an owner keeping no inventory, a slot that is not, an empty slot, and a section none of which is carried
  /// with a use left.
  pub fn find_quick_item(
    self,
    registry: &ObjectRegistry,
    owner: ObjectId,
    slot: u8,
  ) -> Result<ObjectId, InventoryRefusal> {
    Inventory::find_owner(registry, owner).ok_or(InventoryRefusal::NoOwner)?;

    let section: &str = self.get_quick_section(owner, slot)?;

    self
      .list(registry, owner)
      .into_iter()
      .filter(|(_, place)| !matches!(place, ItemPlace::Slot(_)))
      .map(|(item, _)| item)
      .find(|item| {
        registry
          .get_records()
          .get(*item)
          .is_some_and(|record| record.section == section)
          && self.get_uses_left(registry, *item) > 0
      })
      .ok_or(InventoryRefusal::NoneCarried)
  }

  /// Returns how many items of `section` `owner` holds anywhere, as the HUD counts a quick slot
  /// (`dwfGetSameItemCount` over all it holds).
  pub fn count_section(self, registry: &ObjectRegistry, owner: ObjectId, section: &str) -> usize {
    registry
      .get_children(owner)
      .iter()
      .filter(|child| {
        registry
          .get_records()
          .get(**child)
          .is_some_and(|record| record.section == section)
      })
      .count()
  }
}
