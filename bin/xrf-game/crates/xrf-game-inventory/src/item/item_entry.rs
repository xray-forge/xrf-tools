use xrf_game_archive::Archived;

use crate::item::item_place::ItemPlace;

/// Place of a held item, and when it was placed. The belt and the ruck are ordered by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ItemEntry {
  #[archived(required)]
  pub place: ItemPlace,
  /// Number of placements the inventory had made when it placed the item.
  pub order: u64,
}
