use std::path::Path;

use serde::Serialize;

/// Report of `docs describe`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocsDescribeReport {
  path: String,
  commands: usize,
}

impl DocsDescribeReport {
  /// Creates the report of a description of `commands` written to `path`.
  pub(crate) fn new(path: &Path, commands: usize) -> Self {
    Self {
      path: xrf_fs::format_portable_path(path),
      commands,
    }
  }
}
