use serde::Serialize;

use crate::render_map::failed_level_map::FailedLevelMap;
use crate::render_map::level_map_report::LevelMapReport;

/// Report of `level render-map`: the maps drawn, or planned in a dry run, and the levels that failed.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelRenderMapReport {
  pub is_dry_run: bool,
  pub maps: Vec<LevelMapReport>,
  pub failed: Vec<FailedLevelMap>,
}
