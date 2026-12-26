use serde::{Deserialize, Serialize};

/// Number of detail slots by outcome.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailSlotCounts {
  /// Slots that plant nothing.
  pub unplanted: u32,
  /// Slots that plant something at zero density only, which are cleared.
  pub emptied: u32,
  /// Planted slots that touch no face of the ray model, which stay unlit.
  pub untouched: u32,
  pub lit: u32,
}
