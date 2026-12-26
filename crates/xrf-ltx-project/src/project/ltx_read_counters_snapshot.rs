use serde::{Deserialize, Serialize};

/// Read and parse counts of a project at one moment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxReadCountersSnapshot {
  /// Config reads from the mounted sources, counting every read of the same file.
  pub reads: u64,
  /// Bytes returned by those reads.
  pub bytes_read: u64,
  /// Parses of a config into a document.
  pub parses: u64,
  /// Requests for a config's include list, one per config when a project opens; each uses the cached document.
  pub include_scans: u64,
  /// Roots resolved, with includes merged and inheritance flattened.
  pub resolutions: u64,
}
