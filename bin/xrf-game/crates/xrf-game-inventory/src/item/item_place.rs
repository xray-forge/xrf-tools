use xrf_game_serialization::StateSerialize;

use crate::slot::slot_definitions::SlotDefinitions;
use crate::slot::slot_id::SlotId;

/// Place of a held item. In their order, places are the slots by theirs, then the pack.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, StateSerialize)]
pub enum ItemPlace {
  #[state(tag = 0)]
  Slot(SlotId),
  /// The pack, X-Ray's ruck, which holds what is in no slot.
  #[state(tag = 1)]
  Pack,
}

impl ItemPlace {
  /// Name of the pack beside those of the slots.
  pub const PACK: &'static str = "pack";

  /// Returns the name of the place: that of its slot among `slots`, or [`Self::PACK`].
  pub fn get_name(self, slots: &SlotDefinitions) -> &str {
    match self {
      Self::Slot(slot) => slots.get_name(slot).unwrap_or_default(),
      Self::Pack => Self::PACK,
    }
  }
}
