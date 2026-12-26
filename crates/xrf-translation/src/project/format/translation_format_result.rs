use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use xrf_job::JobOutcome;

/// Outcome of one format run or check.
///
/// The fields match those of `LtxProjectFormatResult`, so both `format --check` commands report one shape.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslationFormatResult {
  /// Whether the run reached the last file or was cancelled between files.
  pub outcome: JobOutcome,
  /// Time since the caller created the job handle.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Part of `duration` that passed before the first file.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub startup_duration: Duration,
  /// Sources that were not canonical, rewritten by a run and reported by a check.
  pub invalid_files: usize,
  /// Paths of the sources counted by `invalid_files`, in selection order.
  pub to_format: Vec<PathBuf>,
  pub total_files: usize,
  pub valid_files: usize,
}

impl TranslationFormatResult {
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

  /// Records whether one source was canonical.
  pub(crate) fn record(&mut self, path: PathBuf, is_changed: bool) {
    if is_changed {
      self.invalid_files += 1;
      self.to_format.push(path);
    } else {
      self.valid_files += 1;
    }

    self.total_files += 1;
  }
}
