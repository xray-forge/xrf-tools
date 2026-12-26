use serde::{Deserialize, Serialize};

/// Values a VFS snapshot retains now, and the reads they have served.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayCacheStats {
  pub entries: usize,
  /// Source length of everything retained, an estimate of its parsed size.
  pub bytes: u64,
  /// Reads served from a retained value, without a parse.
  pub hits: u64,
  /// Reads that ran the parse; with `hits`, the number of parse requests.
  pub misses: u64,
  /// Values parsed but not retained, because the budget had no room.
  pub refused: u64,
}
