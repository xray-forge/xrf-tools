use serde::Serialize;
use xray_level::{LevelFile, LevelGeomFile, LevelVisualsChunk};

use crate::info::level_geom_report::LevelGeomReport;
use crate::info::level_header_report::LevelHeaderReport;
use crate::info::level_shaders_report::LevelShadersReport;
use crate::info::level_structure_report::LevelStructureReport;
use crate::info::level_visuals_report::LevelVisualsReport;

/// Report of `xray-level info`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelInfoReport {
  header: LevelHeaderReport,
  shaders: LevelShadersReport,
  /// Visual counts, absent for a level without a visuals chunk, which draws nothing.
  visuals: Option<LevelVisualsReport>,
  /// Counts of `level.geom`, absent when the level holds none.
  geometry: Option<LevelGeomReport>,
  /// Counts of `level.geomx`, the fast-path geometry, absent when the level holds none.
  detail_geometry: Option<LevelGeomReport>,
  structure: LevelStructureReport,
}

impl LevelInfoReport {
  pub(crate) fn new(
    level: &LevelFile,
    visuals: Option<&LevelVisualsChunk>,
    geometry: Option<&LevelGeomFile>,
    detail_geometry: Option<&LevelGeomFile>,
  ) -> Self {
    Self {
      header: LevelHeaderReport::of(level),
      shaders: LevelShadersReport::of(level),
      visuals: visuals.map(LevelVisualsReport::of),
      geometry: geometry.map(LevelGeomReport::of),
      detail_geometry: detail_geometry.map(LevelGeomReport::of),
      structure: LevelStructureReport::of(level),
    }
  }
}
