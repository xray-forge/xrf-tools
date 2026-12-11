use serde::Serialize;
use xrf_object_rawdata::ObjectGeometryStats;
use xrf_report::Report;

/// What `object verify` found: its checks beside its geometry stats.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ObjectVerifyReport<'a> {
  stats: &'a ObjectGeometryStats,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> ObjectVerifyReport<'a> {
  /// The report of a verification that counted `stats` and found `report`.
  pub(crate) fn new(stats: &'a ObjectGeometryStats, report: &'a Report) -> Self {
    Self { stats, report }
  }
}
