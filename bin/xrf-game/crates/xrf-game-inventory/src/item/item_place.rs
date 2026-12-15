use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// Where a held item is, X-Ray's `SInvItemPlace`: in one of its owner's slots, on the belt, or in the ruck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Archived)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ItemPlace {
  /// In the slot of that number, from 1.
  #[archived(tag = 0)]
  Slot(u8),
  #[archived(tag = 1)]
  Belt,
  #[archived(tag = 2)]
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
