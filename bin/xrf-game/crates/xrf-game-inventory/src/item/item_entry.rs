use xrf_game_serialization::StateSerialize;

use crate::item::item_place::ItemPlace;

/// Place of a held item, and when it was placed. The belt and the ruck are ordered by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ItemEntry {
  #[state(required)]
  pub place: ItemPlace,
  /// Number of placements the inventory had made when it placed the item.
  pub order: u64,
}
