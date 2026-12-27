use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_game_serialization::StateSerialize;

/// Place of a held item, X-Ray's `SInvItemPlace`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, StateSerialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ItemPlace {
  /// Slot with this number, from 1.
  #[state(tag = 0)]
  Slot(u8),
  #[state(tag = 1)]
  Belt,
  #[state(tag = 2)]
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
