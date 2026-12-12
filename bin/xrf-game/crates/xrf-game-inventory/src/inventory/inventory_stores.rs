use xrf_game_objects::{ObjectLifecycle, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::item::item_entry::ItemEntry;
use crate::quick::quick_slots::QuickSlots;

/// Every owner's inventory as monolith's `CInventory` keeps it, as rows of the world: where each held item stands (a
/// slot, the belt or the ruck) and each owner's slot in hand. Who holds an item is the registry's parent relation;
/// these keep only places, so an item the registry gives an owner stands nowhere until placed, as a spawned child does
/// until its owner takes it.
///
/// Places live while their item is online: an item taken offline with its owner loses its place, as monolith clears its
/// client data, and is placed again when it comes back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InventoryStores {
  pub places: Store<ItemEntry>,
  /// Each owner's slot in hand, absent for none.
  pub active: Store<u8>,
  /// Each owner's quick slots, absent while none names a section. Owner data, kept offline as the actor's save keeps
  /// it.
  pub quick: Store<QuickSlots>,
  /// Placements made, ordering the belt and the ruck.
  pub placements: u64,
}

impl InventoryStores {
  /// Drops the places of items released or taken offline, the hands of owners released or taken offline, and the quick
  /// slots of owners released.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.places.forget(lifecycle);
    self.places.forget_offline(lifecycle);
    self.active.forget(lifecycle);
    self.active.forget_offline(lifecycle);
    self.quick.forget(lifecycle);
  }
}

impl StateDigest for InventoryStores {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      places,
      active,
      quick,
      placements,
    } = self;

    places.digest(hasher);
    active.digest(hasher);
    quick.digest(hasher);
    placements.digest(hasher);
  }
}
