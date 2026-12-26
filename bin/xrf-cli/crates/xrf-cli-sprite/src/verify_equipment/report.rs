use std::path::Path;

use serde::Serialize;
use xrf_report::Report;

/// Report of `sprite verify-equipment`, with the system LTX the grid was read from.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SpriteVerifyEquipmentReport {
  system_ltx: String,
  #[serde(flatten)]
  report: Report,
}

impl SpriteVerifyEquipmentReport {
  pub(crate) fn new(system_ltx: &Path, report: Report) -> Self {
    Self {
      system_ltx: xrf_fs::format_portable_path(system_ltx),
      report,
    }
  }
}
