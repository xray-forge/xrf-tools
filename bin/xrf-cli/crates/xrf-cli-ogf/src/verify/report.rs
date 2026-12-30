use serde::Serialize;
use xrf_report::Report;

use crate::verify::ogf_verification_stats::OgfVerificationStats;

/// Report of `xray-ogf verify`: its checks beside its stats.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OgfVerifyReport<'a> {
  stats: &'a OgfVerificationStats,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> OgfVerifyReport<'a> {
  /// Creates the report of a sweep from its `stats` and `report`.
  pub(crate) fn new(stats: &'a OgfVerificationStats, report: &'a Report) -> Self {
    Self { stats, report }
  }
}
