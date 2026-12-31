use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::inventory::inventory_mut::InventoryMut;
use crate::place::item_entry::ItemEntry;
use crate::place::item_place::ItemPlace;

impl InventoryMut<'_> {
  /// Places a newly held `item` in the first slot that fills with it and has a place left, else in the pack, and
  /// returns where it is once `owner` is settled. An owner that wields what it takes has an item of a drawn slot in an
  /// empty hand.
  pub(crate) fn place(&mut self, registry: &ObjectRegistry, owner: ObjectId, item: ObjectId) -> ItemPlace {
    let place: ItemPlace = self.put(registry, owner, item);

    self.settle_worn(registry, owner, [Some(place), None]);

    self.get().get_place(item).unwrap_or(place)
  }

  /// Puts a newly held `item` where [`Self::place`] says, and leaves `owner` to be settled.
  pub(super) fn put(&mut self, registry: &ObjectRegistry, owner: ObjectId, item: ObjectId) -> ItemPlace {
    let read: Inventory<'_> = self.get();
    let is_auto_wield: bool = read
      .find_inventory(registry, owner)
      .is_some_and(|inventory| inventory.is_auto_wield);
    let Some(slot) = read.find_free_slot(registry, owner, item) else {
      self.set_place(item, ItemPlace::Pack);

      return ItemPlace::Pack;
    };
    let place: ItemPlace = ItemPlace::Slot(slot);

    self.set_place(item, place);

    if is_auto_wield {
      self.take_in_hand(owner, slot);
    }

    place
  }

  /// Takes `item`, which its holder lets go of, out of its place and out of the hand. In a slot that is refilled, the
  /// next item takes its place among the slot's items, and so in hand. An item that nothing holds has no place.
  pub(crate) fn leave_place(&mut self, registry: &ObjectRegistry, item: ObjectId) {
    let Some(owner) = registry.get_parent(item) else {
      return;
    };
    let entry: Option<ItemEntry> = self.stores.places.remove(item);
    let left: Option<ItemPlace> = entry.map(|entry| entry.place);

    if let Some(entry) = entry
      && let ItemPlace::Slot(slot) = entry.place
      && let Some(next) = self.get().find_refill(registry, owner, slot, item)
    {
      self.stores.places.insert(next, entry, self.tick);
    }

    self.leave_hand(registry, owner, left);
    self.settle_worn(registry, owner, [left, None]);
  }

  /// Records `place` for `item`, last among the items there.
  pub(crate) fn set_place(&mut self, item: ObjectId, place: ItemPlace) {
    self.stores.placements += 1;

    let entry: ItemEntry = ItemEntry {
      place,
      order: self.stores.placements,
    };

    self.stores.places.insert(item, entry, self.tick);
  }

  /// Swaps the order in which two items of one slot were placed.
  pub(super) fn swap_order(&mut self, first: ObjectId, second: ObjectId) {
    if let (Some(former), Some(latter)) = (
      self.stores.places.get(first).copied(),
      self.stores.places.get(second).copied(),
    ) {
      self.stores.places.insert(first, latter, self.tick);
      self.stores.places.insert(second, former, self.tick);
    }
  }
}
