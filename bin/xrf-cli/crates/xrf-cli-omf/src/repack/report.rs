use serde::Serialize;
use xrf_report::Report;

/// Report of `xray-omf repack --verify`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfRepackVerifyReport {
  /// Number of files checked; the findings name every one that did not come back identical.
  checked: u32,
  #[serde(flatten)]
  report: Report,
}

impl OmfRepackVerifyReport {
  pub(crate) fn new(checked: u32, report: Report) -> Self {
    Self { checked, report }
  }
}
