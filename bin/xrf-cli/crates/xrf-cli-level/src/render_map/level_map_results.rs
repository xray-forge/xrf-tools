use crate::render_map::failed_level_map::FailedLevelMap;
use crate::render_map::level_map_report::LevelMapReport;

/// Maps that a run made, and the levels whose maps failed.
#[derive(Debug, Default)]
pub(crate) struct LevelMapResults {
  pub maps: Vec<LevelMapReport>,
  pub failures: Vec<FailedLevelMap>,
}
