use std::path::Path;

use serde::Serialize;
use xrf_report::Report;

/// Report of a packed-file `verify`, with the path it read, which the envelope does not carry.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PackedFileVerifyReport {
  path: String,
  #[serde(flatten)]
  report: Report,
}

impl PackedFileVerifyReport {
  pub(crate) fn new(path: &Path, report: Report) -> Self {
    Self {
      path: xrf_fs::format_portable_path(path),
      report,
    }
  }
}
