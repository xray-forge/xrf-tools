use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxProjectFormatResult {
  /// Whether the run reached the end of the set or was stopped between files.
  pub outcome: JobOutcome,
  /// Everything the run took, measured from when its caller created the job handle.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// How much of `duration` had already passed when the per-file work began.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub startup_duration: Duration,
  pub invalid_files: usize,
  pub to_format: Vec<PathBuf>,
  pub total_files: usize,
  pub valid_files: usize,
}

impl LtxProjectFormatResult {
  pub fn new() -> Self {
    Self {
      outcome: JobOutcome::Completed,
      duration: Duration::ZERO,
      startup_duration: Duration::ZERO,
      invalid_files: 0,
      to_format: Vec::new(),
      total_files: 0,
      valid_files: 0,
    }
  }

  /// Records the verdict for one checked config.
  ///
  /// Shared by the file-based formatter and the project check, which differ only in how they obtain the contents.
  pub(crate) fn record_checked(&mut self, path: PathBuf, is_formatted: bool) {
    if is_formatted {
      self.valid_files += 1;
    } else {
      self.invalid_files += 1;
      self.to_format.push(path);
    }

    self.total_files += 1;
  }
}
