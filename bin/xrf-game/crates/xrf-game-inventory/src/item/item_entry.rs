use xrf_game_objects::{StateDigest, StateHasher};

use crate::item::item_place::ItemPlace;

/// Where a held item stands and when it came there, which orders the belt and the ruck as X-Ray's lists keep them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemEntry {
  pub place: ItemPlace,
  /// The inventory's count of placements when it was placed.
  pub order: u64,
}

impl StateDigest for ItemEntry {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { place, order } = self;

    place.digest(hasher);
    order.digest(hasher);
  }
}
