use serde::Serialize;
use xray_level::{LevelAiGraphStats, LevelGeometryStats};
use xrf_report::Report;

/// Report of `xray-level verify`: its checks beside its stats, with no AI stats when the level's AI map is missing or
/// unreadable.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelVerifyReport<'a> {
  stats: &'a LevelGeometryStats,
  ai_stats: Option<&'a LevelAiGraphStats>,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> LevelVerifyReport<'a> {
  /// Creates the report of a sweep from its `stats`, `ai_stats` and `report`.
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
