use std::time::Duration;

use xrf_report::Report;

use crate::verify::ogf_verification_stats::OgfVerificationStats;

/// Result of a sweep: the report and the counts behind it.
#[derive(Debug)]
pub(crate) struct OgfVerificationResult {
  pub stats: OgfVerificationStats,
  pub duration: Duration,
  pub report: Report,
}
