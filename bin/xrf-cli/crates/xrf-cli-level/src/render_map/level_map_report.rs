use serde::Serialize;
use xrf_level_map_renderer::{LevelMapPlan, LevelMapRequest};
use xrf_level_source::LevelMapArea;

use crate::render_map::drawn_level_map::DrawnLevelMap;
use crate::render_map::level_map_files::LevelMapFiles;

/// One map of a `level render-map` report: its level, its file and what it covers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMapReport {
  level: String,
  destination: String,
  /// SVG of the annotations; left out when there are none, or they are drawn into the map.
  #[serde(skip_serializing_if = "Option::is_none")]
  annotations: Option<String>,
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
    files: &LevelMapFiles,
    request: &LevelMapRequest,
    plan: LevelMapPlan,
    weather: Option<String>,
    drawn: Option<DrawnLevelMap>,
  ) -> Self {
    Self {
      level: level.to_owned(),
      destination: xrf_fs::format_portable_path(files.get_map_path()),
      annotations: files.get_annotations_path().map(xrf_fs::format_portable_path),
      area: request.area,
      bottom: request.bottom,
      top: request.top,
      plan,
      weather,
      drawn,
    }
  }
}
