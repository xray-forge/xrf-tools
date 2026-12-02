use std::time::Duration;

use xrf_report::Report;

use crate::commands::ogf::verify::ogf_verification_stats::OgfVerificationStats;

/// Outcome of a sweep: a finalized report and the counts behind it.
#[derive(Debug)]
pub(crate) struct OgfVerificationResult {
  pub stats: OgfVerificationStats,
  pub duration: Duration,
  pub report: Report,
}
