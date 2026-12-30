use xray_thm::{ThmFile, ThmFormat, ThmTextureType};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

/// External normal map a bump descriptor names, with the map's own descriptor.
///
/// `CImageManager::MakeGameTexture` checks that descriptor before the map replaces the derived normals.
pub struct BuildThmTextureNormalMap {
  pub descriptor: ThmFile,
  pub image: RgbaImage,
}

impl BuildThmTextureNormalMap {
  /// Returns the pixels when the SDK would accept the map for the bump `name`, built from a source of `size`.
  ///
  /// # Errors
  ///
  /// Returns an error when the map's descriptor is not a normal map, its format is not 32-bit RGBA, or its size is not
  /// the source's.
  pub(crate) fn accept(self, name: &str, size: (u32, u32)) -> XrfResult<RgbaImage> {
    if self.descriptor.texture_type.unwrap_or_default() != ThmTextureType::NormalMap {
      return Err(XrfError::invalid(format!(
        "External normal map '{name}' is not described as a normal map, the only type the SDK takes for one"
      )));
    }

    if self.descriptor.texture_param.as_ref().map(|param| param.format) != Some(ThmFormat::Rgba) {
      return Err(XrfError::invalid(format!(
        "External normal map '{name}' is not described as 32-bit RGBA, the only format the SDK takes for one"
      )));
    }

    if self.image.dimensions() != size {
      return Err(XrfError::invalid(format!(
        "External normal map '{name}' is {}x{} and the bump source {}x{}, which the SDK refuses",
        self.image.width(),
        self.image.height(),
        size.0,
        size.1
      )));
    }

    Ok(self.image)
  }
}
