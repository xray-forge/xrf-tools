use serde::Serialize;
use xray_object_rawdata::ObjectGeometryStats;
use xrf_report::Report;

/// Report of `xray-object verify`: its checks beside its geometry stats.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ObjectVerifyReport<'a> {
  stats: &'a ObjectGeometryStats,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> ObjectVerifyReport<'a> {
  /// Creates the report of a verification from its `stats` and `report`.
  pub(crate) fn new(stats: &'a ObjectGeometryStats, report: &'a Report) -> Self {
    Self { stats, report }
  }
}
