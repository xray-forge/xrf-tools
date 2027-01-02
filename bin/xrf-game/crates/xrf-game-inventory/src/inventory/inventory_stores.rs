use xrf_game_objects::ObjectLifecycle;
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Persistent, Store};

use crate::money::money_store::MoneyStore;
use crate::place::item_entry::ItemEntry;
use crate::quick::quick_slots::QuickSlots;
use crate::slot::slot_id::SlotId;

/// Inventories of every owner as rows of the world: the place of each held item, the slots in hand, the quick
/// slots and the money.
///
/// The registry's parent relation says who holds an item. Rows last until their object is released, so an owner comes
/// back online with everything where it was. An item of an owner without a row is not placed yet: it was given while
/// the owner was offline, and is placed when the owner comes online. What a box holds, or lies loose in a bag, never
/// has a place.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct InventoryStores {
  pub places: Store<ItemEntry, Persistent>,
  /// Slot in hand of each owner. An owner with empty hands has no row.
  pub active: Store<SlotId, Persistent>,
  /// Slot that each owner last put away, for another or for an empty hand.
  pub previous: Store<SlotId, Persistent>,
  /// Quick slots of each owner that names an item in one.
  pub quick: Store<QuickSlots, Persistent>,
  pub money: MoneyStore,
  /// Number of placements made, which orders the items of one place.
  pub placements: u64,
}

impl InventoryStores {
  /// Removes the places of released items, and the hands, quick slots and money of released owners.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      places,
      active,
      previous,
      quick,
      money,
      // The placement count belongs to no object.
      placements: _,
    } = self;

    places.forget(lifecycle);
    active.forget(lifecycle);
    previous.forget(lifecycle);
    quick.forget(lifecycle);
    money.forget(lifecycle);
  }
}
