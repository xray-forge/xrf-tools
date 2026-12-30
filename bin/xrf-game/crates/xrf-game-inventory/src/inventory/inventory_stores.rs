use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Online, Persistent, Store};

use crate::item::item_entry::ItemEntry;
use crate::quick::quick_slots::QuickSlots;
use crate::slot::slot_id::SlotId;

/// Inventories of every owner as rows of the world: the place of each held item, the slot in hand and the quick slots.
///
/// The registry's parent relation says who holds an item. An item it gives to an owner has no place until it is placed.
/// Places last while their item is online, and an item that comes back online is placed again.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct InventoryStores {
  pub places: Store<ItemEntry, Online>,
  /// Slot in hand of each owner. An owner with empty hands has no row.
  pub active: Store<SlotId, Online>,
  /// Quick slots of each owner that names an item in one. They are kept offline, as the actor's save keeps them.
  pub quick: Store<QuickSlots, Persistent>,
  /// Number of placements made, which orders the items of one place.
  pub placements: u64,
}

impl InventoryStores {
  /// Removes the places of items and the hands of owners that were released or went offline, and the quick slots of
  /// released owners.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      places,
      active,
      quick,
      // The placement count belongs to no object.
      placements: _,
    } = self;

    places.forget(lifecycle);
    active.forget(lifecycle);
    quick.forget(lifecycle);
  }
}
