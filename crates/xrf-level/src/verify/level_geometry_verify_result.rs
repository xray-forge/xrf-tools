use std::time::Duration;

use xrf_report::Report;

use crate::verify::level_geometry_stats::LevelGeometryStats;

/// Report of a level geometry check and its counts.
#[derive(Debug)]
pub struct LevelGeometryVerifyResult {
  pub stats: LevelGeometryStats,
  pub duration: Duration,
  pub report: Report,
}
