use std::path::Path;
use std::time::Duration;

use serde::Serialize;

/// Report of a conversion that read one file or directory and wrote another.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileConversionReport {
  destination: String,
  #[serde(with = "xrf_units::duration_ms")]
  read_duration: Duration,
  source: String,
  #[serde(with = "xrf_units::duration_ms")]
  write_duration: Duration,
}

impl FileConversionReport {
  pub fn new(source: &Path, destination: &Path, read_duration: Duration, write_duration: Duration) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      read_duration,
      source: xrf_fs::format_portable_path(source),
      write_duration,
    }
  }
}
