use std::time::Duration;

use xrf_report::Report;

use crate::verify::level_geometry_stats::LevelGeometryStats;

/// What a sweep of a level's geometry concluded: the report a caller judges, and the counts behind it.
#[derive(Debug)]
pub struct LevelGeometryVerifyResult {
  pub stats: LevelGeometryStats,
  pub duration: Duration,
  pub report: Report,
}
