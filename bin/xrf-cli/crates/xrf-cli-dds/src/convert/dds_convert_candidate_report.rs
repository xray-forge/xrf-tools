use std::time::Duration;

use serde::Serialize;
use xrf_dds::DdsEncodeAttempt;

use crate::dds_compatibility_report::DdsCompatibilityReport;

/// Cost of one candidate format, written or only compared.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DdsConvertCandidateReport {
  format: String,
  /// File size in bytes, header included.
  file_bytes: u64,
  /// Size in bytes once uploaded: the whole mip chain without the header.
  gpu_bytes: u64,
  #[serde(with = "xrf_units::duration_ms")]
  encode_duration: Duration,
  /// Peak signal-to-noise ratio against the source's pixels, absent when nothing was lost.
  psnr: Option<f64>,
  /// Root mean square error per channel, in eight-bit units.
  channel_rmse: [f64; 4],
  /// Support of the format by each renderer.
  compatibility: Vec<DdsCompatibilityReport>,
}

impl DdsConvertCandidateReport {
  pub(crate) fn new(attempt: &DdsEncodeAttempt) -> Self {
    Self {
      format: attempt.candidate.label().to_owned(),
      file_bytes: attempt.file_bytes,
      gpu_bytes: attempt.gpu_bytes,
      encode_duration: attempt.encode_duration,
      psnr: attempt.difference.psnr,
      channel_rmse: attempt.difference.channel_rmse,
      compatibility: DdsCompatibilityReport::list_all(attempt.candidate),
    }
  }
}
