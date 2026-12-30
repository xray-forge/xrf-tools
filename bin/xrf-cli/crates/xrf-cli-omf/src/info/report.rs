use serde::Serialize;
use xray_omf::OmfFile;

use crate::info::omf_motion_report::OmfMotionReport;
use crate::info::omf_part_report::OmfPartReport;

/// Report of `xray-omf info`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfInfoReport {
  bones: usize,
  motions: Vec<OmfMotionReport>,
  parts: Vec<OmfPartReport>,
  version: u16,
}

impl OmfInfoReport {
  pub(crate) fn new(file: &OmfFile) -> Self {
    Self {
      bones: file.bank.get_bones_count(),
      motions: OmfMotionReport::list(file),
      parts: OmfPartReport::list(file),
      version: file.bank.version,
    }
  }
}
