use xrf_game_objects::Archived;

use crate::item::item_place::ItemPlace;

/// Where a held item stands and when it came there, which orders the belt and the ruck as X-Ray's lists keep them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ItemEntry {
  #[archived(required)]
  pub place: ItemPlace,
  /// The inventory's count of placements when it was placed.
  pub order: u64,
}
