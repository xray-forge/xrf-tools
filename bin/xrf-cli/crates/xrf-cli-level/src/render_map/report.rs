use std::path::Path;

use serde::Serialize;
use xrf_level_map_renderer::{LevelMapPlan, LevelMapRequest};
use xrf_level_source::LevelMapArea;
use xrf_world::WorldLevelFindings;

/// Report of `level render-map`: the map, its file, and what of the level it lacks.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelRenderMapReport {
  is_dry_run: bool,
  level: String,
  destination: String,
  area: LevelMapArea,
  bottom: f32,
  top: f32,
  #[serde(flatten)]
  plan: LevelMapPlan,
  /// Weather cycle that lights the map; `None` for the fixed noon of a game without cycles.
  weather: Option<String>,
  /// Parts of the level that could not be drawn; `None` when nothing was drawn.
  findings: Option<WorldLevelFindings>,
}

impl LevelRenderMapReport {
  pub(crate) fn new(
    level: &str,
    destination: &Path,
    request: &LevelMapRequest,
    plan: LevelMapPlan,
    weather: Option<String>,
    findings: Option<WorldLevelFindings>,
  ) -> Self {
    Self {
      is_dry_run: findings.is_none(),
      level: level.to_owned(),
      destination: xrf_fs::format_portable_path(destination),
      area: request.area,
      bottom: request.bottom,
      top: request.top,
      plan,
      weather,
      findings,
    }
  }
}
