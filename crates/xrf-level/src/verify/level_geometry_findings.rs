use std::time::Duration;

use xrf_report::{CheckId, CheckReport, Finding, Report, Status};

use crate::verify::level_geometry_stats::LevelGeometryStats;

/// Counts and findings gathered by the geometry checks.
#[derive(Debug, Default)]
pub(crate) struct LevelGeometryFindings {
  pub stats: LevelGeometryStats,
  pub read: Vec<Finding>,
  pub ranges: Vec<Finding>,
  pub geometry: Vec<Finding>,
}

impl LevelGeometryFindings {
  /// Returns the counts and the report, one check per list of findings.
  pub(crate) fn into_report(self, duration: Duration) -> (LevelGeometryStats, Report) {
    (
      self.stats,
      Report::new(vec![
        Self::check("read", self.read, duration),
        Self::check("ranges", self.ranges, duration),
        Self::check("geometry", self.geometry, duration),
      ]),
    )
  }

  /// Creates the check `level.<id>`, passed when there are no findings.
  fn check(id: &str, findings: Vec<Finding>, duration: Duration) -> CheckReport {
    CheckReport::new(
      CheckId::new(format!("level.{id}")).expect("Expected a non-empty check id"),
      Status::from_is_valid(findings.is_empty()),
      Some(duration),
      findings,
    )
  }
}
