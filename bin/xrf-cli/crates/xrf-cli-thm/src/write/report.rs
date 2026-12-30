use std::path::Path;

use serde::Serialize;
use xray_thm::ThmFile;

/// Report of `xray-thm write`: the descriptor's content and destination.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThmWriteReport {
  descriptor: ThmFile,
  destination: String,
  is_dry_run: bool,
  source: String,
}

impl ThmWriteReport {
  pub(crate) fn new(source: &Path, destination: &Path, descriptor: ThmFile, is_dry_run: bool) -> Self {
    Self {
      descriptor,
      destination: xrf_fs::format_portable_path(destination),
      is_dry_run,
      source: xrf_fs::format_portable_path(source),
    }
  }
}
