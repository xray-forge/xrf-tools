use xray_level::{DetailModel, DetailVertex};

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::details::level_detail_cell::LevelDetailCell;

/// Texture of detail objects and the part of the atlas that holds it.
pub(crate) struct LevelDetailTexture {
  pub(crate) name: String,
  pub(crate) cell: LevelDetailCell,
  pub(crate) place: LevelBuildAtlasPlace,
}

impl LevelDetailTexture {
  /// Returns `model` with this texture and its coordinates moved from the atlas into it.
  pub(crate) fn dress(&self, model: &DetailModel) -> DetailModel {
    DetailModel {
      texture: self.name.clone(),
      vertices: model
        .vertices
        .iter()
        .map(|vertex| {
          let (u, v) = self.place.restore(vertex.u, vertex.v);

          DetailVertex { u, v, ..*vertex }
        })
        .collect(),
      ..model.clone()
    }
  }
}
