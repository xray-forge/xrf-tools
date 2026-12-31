use serde::Serialize;
use xray_gamemtl::GameMtlFile;
use xray_level::{LevelShadersChunk, LevelSurfaceMaterials};
use xrf_collections::BTreeSet;

use crate::materials::level_materials_summary::LevelMaterialsSummary;
use crate::materials::level_materials_surface::LevelMaterialsSurface;

/// Report of `xray-level materials`: a summary, then each shader table entry with the materials beneath it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsReport {
  pub level: String,
  pub summary: LevelMaterialsSummary,
  pub surfaces: Vec<LevelMaterialsSurface>,
}

impl LevelMaterialsReport {
  /// Creates the report of `survey`, naming entries from the level's shader table and materials from `library`.
  pub(crate) fn new(
    level: String,
    survey: &LevelSurfaceMaterials,
    shaders: Option<&LevelShadersChunk>,
    library: Option<&GameMtlFile>,
  ) -> Self {
    let surfaces: Vec<LevelMaterialsSurface> = survey
      .surfaces
      .iter()
      .map(|(index, tally)| LevelMaterialsSurface::of(*index, tally, shaders, library))
      .collect();
    let area: f64 = survey.surfaces.values().map(|tally| tally.area).sum();
    let uncovered: f64 = survey.surfaces.values().map(|tally| tally.uncovered_area).sum();

    Self {
      level,
      summary: LevelMaterialsSummary {
        surfaces: surfaces.len(),
        area,
        covered_share: if area > 0.0 { 1.0 - uncovered / area } else { 0.0 },
        materials: survey
          .surfaces
          .values()
          .flat_map(|tally| tally.materials.keys())
          .collect::<BTreeSet<_>>()
          .len(),
        unread_visuals: survey.unread_visuals,
      },
      surfaces,
    }
  }
}
