use xrf_dds::DdsFile;
use xrf_error::XrfError;
use xrf_extension::XrayExtension;
use xrf_image::{PngFile, RgbaImage};
use xrf_model_gltf_import::{GltfMaterialName, ModelImageReference};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::model_material::ModelMaterial;
use crate::model_picture::ModelPicture;
use crate::model_picture_source::ModelPictureSource;

/// Finds the textures of the game data that an export copied into a model.
pub(crate) struct TextureMatch<'a> {
  pub(crate) search: &'a XraySearch,
}

impl TextureMatch<'_> {
  /// Largest difference of a colour from the texture's, of 255. Decoders of compressed textures round differently.
  const TOLERANCE: u8 = 2;

  /// Finds the texture that a picture of a model shows.
  ///
  /// # Errors
  ///
  /// Returns why there is none, phrased with the picture as its subject.
  pub(crate) fn find(&self, picture: &ModelPicture<'_>) -> Result<XrayAsset, String> {
    let Some(name) = picture.materials.first() else {
      return Err(String::from("is the colour of no material"));
    };
    let texture: &str =
      GltfMaterialName::find_texture(name).ok_or_else(|| format!("is of {name}, whose name has no texture"))?;

    if let Some(other) = picture
      .materials
      .iter()
      .find(|it| GltfMaterialName::find_texture(it) != Some(texture))
    {
      return Err(format!("is of {name} and {other}, which name different textures"));
    }

    let asset: XrayAsset = ModelMaterial::locate_texture(self.search, texture)
      .ok_or_else(|| format!("is of {texture}, which is not found"))?;

    // There is nothing to lose with a picture that is not there.
    if !matches!(picture.source, ModelPictureSource::Lost) {
      self
        .compare(&picture.read(self.search)?, &asset)
        .map_err(|reason| format!("is of {texture} and {reason}"))?;
    }

    Ok(asset)
  }

  /// Makes sure that nothing painted on a picture is lost with it.
  fn compare(&self, picture: &[u8], asset: &XrayAsset) -> Result<(), String> {
    let unread = |error: XrfError| format!("cannot be compared with it: {error}");
    let picture: RgbaImage = ModelImageReference::decode(picture).map_err(unread)?;
    let bytes: Vec<u8> = self.search.read_asset(asset).map_err(unread)?;
    let texture: RgbaImage = if XrayExtension::Dds.matches_path(asset.get_logical_path().as_str().as_ref()) {
      DdsFile::read_from_vec(bytes).and_then(|it| it.decode_rgba(0))
    } else {
      PngFile::decode(&bytes)
    }
    .map_err(unread)?;

    if picture.dimensions() != texture.dimensions() {
      return Err(String::from("has another size, so it was changed"));
    }

    // An editor drops the alpha where the material does not use it, which leaves the whole picture opaque.
    let channels: usize = if picture.pixels().all(|it| it.0[3] == u8::MAX) {
      3
    } else {
      4
    };
    let is_same: bool = picture.pixels().zip(texture.pixels()).all(|(first, second)| {
      first.0[..channels]
        .iter()
        .zip(&second.0[..channels])
        .all(|(first, second)| first.abs_diff(*second) <= Self::TOLERANCE)
    });

    if is_same {
      Ok(())
    } else {
      Err(String::from("looks different, so it was changed"))
    }
  }
}
