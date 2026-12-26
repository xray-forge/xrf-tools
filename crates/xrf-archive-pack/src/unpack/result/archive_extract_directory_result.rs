use std::path::Path;

use serde::Serialize;
use xrf_fs::format_path;
use xrf_job::JobOutcome;

use crate::unpack::TreeWriteSummary;

/// Result of extracting one directory.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveExtractDirectoryResult {
  pub prefix: String,
  pub destination: String,
  /// Whether the run finished or was cancelled between entries.
  pub outcome: JobOutcome,
  pub extracted_count: usize,
  pub size: u64,
}

impl ArchiveExtractDirectoryResult {
  /// Creates the result from the summary of the written tree.
  pub(crate) fn of_summary(prefix: String, destination: &Path, summary: &TreeWriteSummary) -> Self {
    Self {
      prefix,
      destination: format_path(destination).to_string(),
      outcome: summary.outcome,
      extracted_count: summary.files,
      size: summary.bytes,
    }
  }

  /// Returns a requested prefix without trailing separators.
  pub(crate) fn normalize_prefix(prefix: &str) -> String {
    prefix.trim_end_matches(['\\', '/']).to_string()
  }
}
