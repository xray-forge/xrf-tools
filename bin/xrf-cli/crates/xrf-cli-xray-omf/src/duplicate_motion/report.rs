use std::path::Path;

use serde::Serialize;
use xray_omf::OmfFile;

/// Report of `xray-omf duplicate-motion`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfDuplicateMotionReport {
  destination: String,
  from: String,
  is_dry_run: bool,
  is_play_once: bool,
  motions: usize,
  source: String,
  to: String,
}

impl OmfDuplicateMotionReport {
  pub(crate) fn new(
    source: &Path,
    destination: &Path,
    file: &OmfFile,
    from: &str,
    to: &str,
    is_play_once: bool,
    is_dry_run: bool,
  ) -> Self {
    Self {
      destination: xrf_fs::format_portable_path(destination),
      from: String::from(from),
      is_dry_run,
      is_play_once,
      motions: file.bank.motions.len(),
      source: xrf_fs::format_portable_path(source),
      to: String::from(to),
    }
  }
}
