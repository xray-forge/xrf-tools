use serde::Serialize;
use xrf_report::Report;

use crate::commands::ogf::verify::ogf_verification_stats::OgfVerificationStats;

/// What `ogf verify` found and counted: its checks as every verify command reports them, beside its stats.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfVerifyReport<'a> {
  stats: &'a OgfVerificationStats,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> OgfVerifyReport<'a> {
  /// The report of a sweep that counted `stats` and found `report`.
  pub(crate) fn new(stats: &'a OgfVerificationStats, report: &'a Report) -> Self {
    Self { stats, report }
  }
}
