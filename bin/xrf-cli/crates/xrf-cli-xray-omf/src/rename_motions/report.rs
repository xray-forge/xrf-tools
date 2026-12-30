use std::path::Path;

use serde::Serialize;
use xray_omf::OmfFile;

/// Report of `xray-omf rename-motions`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfRenameMotionsReport {
  destination: String,
  is_dry_run: bool,
  motions: Vec<String>,
  renamed: usize,
  source: String,
}

impl OmfRenameMotionsReport {
  pub(crate) fn new(source: &Path, destination: &Path, file: &OmfFile, renamed: usize, is_dry_run: bool) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      is_dry_run,
      motions: file.bank.list_motion_names().map(String::from).collect(),
      renamed,
      source: xrf_fs::format_portable_path(source),
    }
  }
}
