use serde::Serialize;
use xray_gamemtl::GameMtlFile;
use xray_level::{LevelShaderEntry, LevelShadersChunk, LevelSurfaceMaterial, LevelSurfaceMaterials};
use xrf_collections::BTreeSet;

/// Report of `xray-level materials`: a summary, then each shader table entry with the materials beneath it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsReport {
  pub level: String,
  pub summary: LevelMaterialsSummary,
  pub surfaces: Vec<LevelMaterialsSurface>,
}

/// Summary of the level's drawn area.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsSummary {
  /// Number of shader table entries that drawable visuals use.
  pub surfaces: usize,
  /// Area of every drawable visual, in square metres.
  pub area: f64,
  /// Share of the area that lies on a collision face.
  pub covered_share: f64,
  /// Number of game materials that surfaces lie on.
  pub materials: usize,
  /// Number of visuals whose geometry could not be read.
  pub unread_visuals: usize,
}

/// Shader table entry and the game materials beneath it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsSurface {
  /// Index in the shader table.
  pub index: u16,
  pub shader: Option<String>,
  pub textures: Vec<String>,
  /// Area of the entry's triangles, in square metres.
  pub area: f64,
  /// Share of the area that lies on no collision face.
  pub uncovered_share: f64,
  /// Materials beneath the entry, the most covered first.
  pub materials: Vec<LevelMaterialsShare>,
}

/// Game material and its share of a surface's covered area.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsShare {
  /// Material id in `gamemtl.xr`, as the collision form stores it.
  pub id: u16,
  /// Material name, if the roots hold a library that names it.
  pub name: Option<String>,
  pub share: f64,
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

impl LevelMaterialsSurface {
  fn of(
    index: u16,
    tally: &LevelSurfaceMaterial,
    shaders: Option<&LevelShadersChunk>,
    library: Option<&GameMtlFile>,
  ) -> Self {
    let (shader, textures): (Option<String>, Vec<String>) =
      match shaders.and_then(|it| it.entries.get(usize::from(index))) {
        Some(LevelShaderEntry::Reference(reference)) => (Some(reference.shader.clone()), reference.textures.clone()),
        _ => (None, Vec::new()),
      };
    let covered: f64 = tally.area - tally.uncovered_area;
    let mut materials: Vec<LevelMaterialsShare> = tally
      .materials
      .iter()
      .map(|(id, area)| LevelMaterialsShare {
        id: *id,
        name: library
          .and_then(|library| library.find_material(u32::from(*id)))
          .map(|material| material.name.clone()),
        share: if covered > 0.0 { area / covered } else { 0.0 },
      })
      .collect();

    materials.sort_by(|first, second| second.share.total_cmp(&first.share));

    Self {
      index,
      shader,
      textures,
      area: tally.area,
      uncovered_share: if tally.area > 0.0 {
        tally.uncovered_area / tally.area
      } else {
        0.0
      },
      materials,
    }
  }
}
