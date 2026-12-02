use serde::Serialize;
use xrf_level::{LevelAiGraphStats, LevelGeometryStats};
use xrf_report::Report;

/// What `level verify` found: its checks beside its stats, the AI map's none where the level ships no map or it
/// could not be read.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelVerifyReport<'a> {
  stats: &'a LevelGeometryStats,
  ai_stats: Option<&'a LevelAiGraphStats>,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> LevelVerifyReport<'a> {
  /// The report of a sweep that counted `stats` and `ai_stats` and found `report`.
  pub(crate) fn new(
    stats: &'a LevelGeometryStats,
    ai_stats: Option<&'a LevelAiGraphStats>,
    report: &'a Report,
  ) -> Self {
    Self {
      stats,
      ai_stats,
      report,
    }
  }
}
