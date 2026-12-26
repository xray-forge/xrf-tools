use std::path::Path;

use serde::Serialize;
use xrf_dds::DdsEncodeAttempt;

use crate::convert::dds_convert_candidate_report::DdsConvertCandidateReport;

/// Report of `dds convert`: the written file and the cost of its format.
///
/// Every figure is relative to the source as decoded. A source in a lossy format is itself lossy, so the error is the
/// loss this conversion adds, not the distance from an original.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DdsConvertReport {
  source: String,
  destination: String,
  width: u32,
  height: u32,
  mipmap_levels: u32,
  /// Cost of the written format.
  written: DdsConvertCandidateReport,
  /// Cost of every other candidate, encoded from the same levels; empty without `--compare`.
  candidates: Vec<DdsConvertCandidateReport>,
}

impl DdsConvertReport {
  pub(crate) fn new(
    source: &Path,
    destination: &Path,
    written: &DdsEncodeAttempt,
    compared: &[DdsEncodeAttempt],
  ) -> Self {
    let metadata = written.file.metadata();

    Self {
      source: xrf_fs::format_portable_path(source),
      destination: xrf_fs::format_portable_path(destination),
      width: metadata.width,
      height: metadata.height,
      mipmap_levels: metadata.mipmap_levels,
      written: DdsConvertCandidateReport::new(written),
      candidates: compared.iter().map(DdsConvertCandidateReport::new).collect(),
    }
  }
}
