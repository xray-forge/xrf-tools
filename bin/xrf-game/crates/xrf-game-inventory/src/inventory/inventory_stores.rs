use xrf_game_archive::Archived;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_world::{Online, Persistent, Store};

use crate::item::item_entry::ItemEntry;
use crate::quick::quick_slots::QuickSlots;

/// Every owner's inventory as monolith's `CInventory` keeps it, as rows of the world: where each held item stands (a
/// slot, the belt or the ruck) and each owner's slot in hand. Who holds an item is the registry's parent relation;
/// these keep only places, so an item the registry gives an owner stands nowhere until placed, as a spawned child does
/// until its owner takes it.
///
/// Places live while their item is online: an item taken offline with its owner loses its place, as monolith clears its
/// client data, and is placed again when it comes back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct InventoryStores {
  pub places: Store<ItemEntry, Online>,
  /// Each owner's slot in hand, absent for none.
  pub active: Store<u8, Online>,
  /// Each owner's quick slots, absent while none names a section. Owner data, kept offline as the actor's save keeps
  /// it.
  pub quick: Store<QuickSlots, Persistent>,
  /// Placements made, ordering the belt and the ruck.
  pub placements: u64,
}

impl InventoryStores {
  /// Drops the places of items released or taken offline, the hands of owners released or taken offline, and the quick
  /// slots of owners released.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    let Self {
      places,
      active,
      quick,
      // A count of placements made, keyed by no object.
      placements: _,
    } = self;

    places.forget(lifecycle);
    active.forget(lifecycle);
    quick.forget(lifecycle);
  }
}
