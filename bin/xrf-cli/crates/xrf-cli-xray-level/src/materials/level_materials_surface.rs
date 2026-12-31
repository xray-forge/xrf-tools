use serde::Serialize;
use xray_gamemtl::GameMtlFile;
use xray_level::{LevelShaderEntry, LevelShadersChunk, LevelSurfaceMaterial};

use crate::materials::level_materials_share::LevelMaterialsShare;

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

impl LevelMaterialsSurface {
  pub(super) fn of(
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
