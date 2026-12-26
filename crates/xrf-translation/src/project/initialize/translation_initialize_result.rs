use std::time::Duration;

use serde::Serialize;

/// Totals of one initialization run.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslationInitializeResult {
  #[serde(with = "xrf_units::duration_ms")]
  pub duration: Duration,
  /// Sources read.
  pub files_read: u32,
  /// Sources rewritten because they lacked a language.
  pub files_initialized: u32,
  /// Files skipped because they are not multi-language JSON sources.
  pub files_skipped: u32,
  /// `null` entries added, one per id and missing language.
  pub keys_added: u32,
}

impl TranslationInitializeResult {
  pub fn new() -> Self {
    Self::default()
  }

  /// Adds one source's totals to the run's.
  pub(crate) fn merge(&mut self, other: &Self) {
    self.files_read += other.files_read;
    self.files_initialized += other.files_initialized;
    self.files_skipped += other.files_skipped;
    self.keys_added += other.keys_added;
  }
}
