use std::path::Path;

use serde::Serialize;

/// Sound that was not imported, or directory that was not read, and why.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SoundImportFinding {
  pub(crate) source: String,
  pub(crate) message: String,
}

impl SoundImportFinding {
  pub(crate) fn new(source: &Path, message: String) -> Self {
    Self {
      source: xrf_fs::format_portable_path(source),
      message,
    }
  }
}
