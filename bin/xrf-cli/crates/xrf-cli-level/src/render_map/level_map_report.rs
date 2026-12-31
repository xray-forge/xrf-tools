use std::path::Path;

use serde::Serialize;
use xrf_level_map_renderer::{LevelMapPlan, LevelMapRequest};
use xrf_level_source::LevelMapArea;

use crate::render_map::drawn_level_map::DrawnLevelMap;

/// One map of a `level render-map` report: its level, its file and what it covers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMapReport {
  level: String,
  destination: String,
  area: LevelMapArea,
  bottom: f32,
  top: f32,
  #[serde(flatten)]
  plan: LevelMapPlan,
  /// Weather cycle that lights the map; `None` for the fixed noon of a game without cycles.
  weather: Option<String>,
  /// Left out of a dry run's report.
  #[serde(flatten)]
  drawn: Option<DrawnLevelMap>,
}

impl LevelMapReport {
  pub(crate) fn new(
    level: &str,
    destination: &Path,
    request: &LevelMapRequest,
    plan: LevelMapPlan,
    weather: Option<String>,
    drawn: Option<DrawnLevelMap>,
  ) -> Self {
    Self {
      level: level.to_owned(),
      destination: xrf_fs::format_portable_path(destination),
      area: request.area,
      bottom: request.bottom,
      top: request.top,
      plan,
      weather,
      drawn,
    }
  }
}
