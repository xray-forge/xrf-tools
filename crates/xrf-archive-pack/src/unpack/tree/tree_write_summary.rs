use std::time::Duration;

use xrf_job::JobOutcome;

/// Totals of one written tree.
pub(crate) struct TreeWriteSummary {
  /// Number of files written, without directory records.
  pub(crate) files: usize,
  /// Total payload bytes of those files.
  pub(crate) bytes: u64,
  /// Whether the run finished or was cancelled between entries.
  pub(crate) outcome: JobOutcome,
  /// Job time at which every directory existed and writing could start.
  pub(crate) prepared_at: Duration,
}
