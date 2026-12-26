use serde::{Deserialize, Serialize};

/// Channel of a colour parameter, by its index in `CPostProcessColor::add_value`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PpeColorChannel {
  Red,
  Green,
  Blue,
}

impl PpeColorChannel {
  /// Every channel, in stored order.
  pub const ALL: [Self; 3] = [Self::Red, Self::Green, Self::Blue];

  /// Returns the channel's display name.
  pub const fn get_name(self) -> &'static str {
    match self {
      Self::Red => "red",
      Self::Green => "green",
      Self::Blue => "blue",
    }
  }
}
