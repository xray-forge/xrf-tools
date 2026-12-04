use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_game_objects::{StateDigest, StateHasher};

/// Where a held item is, X-Ray's `SInvItemPlace`: in one of its owner's slots, on the belt, or in the ruck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemPlace {
  /// In the slot of that number, from 1.
  Slot(u8),
  Belt,
  Ruck,
}

impl Display for ItemPlace {
  /// Writes `slot <n>`, `belt` or `ruck`.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Slot(slot) => write!(formatter, "slot {slot}"),
      Self::Belt => formatter.write_str("belt"),
      Self::Ruck => formatter.write_str("ruck"),
    }
  }
}

impl StateDigest for ItemPlace {
  fn digest(&self, hasher: &mut StateHasher) {
    match self {
      Self::Slot(slot) => {
        0_u8.digest(hasher);
        slot.digest(hasher);
      }
      Self::Belt => 1_u8.digest(hasher),
      Self::Ruck => 2_u8.digest(hasher),
    }
  }
}
