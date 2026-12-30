use std::path::Path;

use serde::Serialize;
use xray_omf::OmfFile;

/// Report of `xray-omf filter-motions`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfFilterMotionsReport {
  destination: String,
  is_dry_run: bool,
  kept: Vec<String>,
  source: String,
  total: usize,
}

impl OmfFilterMotionsReport {
  pub(crate) fn new(source: &Path, destination: &Path, file: &OmfFile, total: usize, is_dry_run: bool) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      is_dry_run,
      kept: file.bank.list_motion_names().map(String::from).collect(),
      source: xrf_fs::format_portable_path(source),
      total,
    }
  }
}
