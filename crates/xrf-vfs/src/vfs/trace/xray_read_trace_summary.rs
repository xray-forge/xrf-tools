use serde::{Deserialize, Serialize};

use crate::vfs::trace::XrayReadTraceHotPath;

/// Totals of the reads performed; `bytes` above `unique_bytes` means the same data was read again.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayReadTraceSummary {
  /// Distinct logical paths read at least once.
  pub paths: usize,
  /// Physical reads performed, equal to `paths` when nothing was read twice.
  pub reads: u64,
  /// Bytes read in total.
  pub bytes: u64,
  /// Bytes read if every path had been read once.
  pub unique_bytes: u64,
  /// Most-read paths, most reads first, limited to the number asked for.
  pub hottest: Vec<XrayReadTraceHotPath>,
}
