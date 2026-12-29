use xrf_error::XrfResult;
use xrf_image::RgbaImage;

use crate::scene::level_scene_texture_file::LevelSceneTextureFile;
use crate::trees::level_lod_strip::LevelLodStrip;

/// Impostor strips of one object, as the Build loads them (`lod\lod_<object>` and its `_nm`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelTreeImpostor {
  pub(crate) color: RgbaImage,
  pub(crate) normal: RgbaImage,
}

impl LevelTreeImpostor {
  /// Encodes the strips as the textures of the model `reference` ([`LevelLodStrip::encode`]).
  ///
  /// They are marked as the model's own; mark them [`LevelSceneTextureFile::is_stand_in`] for a library tree.
  ///
  /// # Errors
  ///
  /// Returns an error when a strip does not encode.
  pub(crate) fn into_textures(self, reference: &str) -> XrfResult<[LevelSceneTextureFile; 2]> {
    let name: String = LevelLodStrip::get_texture_name(reference);

    Ok([
      LevelSceneTextureFile {
        bytes: LevelLodStrip::encode(&self.color)?,
        name: name.clone(),
        is_stand_in: false,
      },
      LevelSceneTextureFile {
        bytes: LevelLodStrip::encode(&self.normal)?,
        name: name + LevelLodStrip::NORMAL_SUFFIX,
        is_stand_in: false,
      },
    ])
  }
}
