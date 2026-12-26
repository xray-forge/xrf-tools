use std::path::Path;

use serde::Serialize;
use xrf_externs::ExternFormat;
use xrf_report::Report;

/// Report of `externs export --check`: the verdict on the artifact and the number of declared externs.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExternsCheckReport {
  /// Judged artifact.
  destination: String,
  /// Number of declared externs, zero when the declarations did not parse.
  externs: usize,
  format: &'static str,
  /// Root of the declarations.
  source: String,
  #[serde(flatten)]
  report: Report,
}

impl ExternsCheckReport {
  pub(crate) fn new(source: &Path, destination: &Path, format: ExternFormat, externs: usize, report: Report) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      externs,
      format: format.as_str(),
      source: xrf_fs::format_portable_path(source),
      report,
    }
  }
}
