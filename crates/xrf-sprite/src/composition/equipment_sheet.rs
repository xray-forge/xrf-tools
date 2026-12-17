use std::path::Path;

use image::RgbaImage;
use xrf_dds::{DdsPng, ImageFormat};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_texture::ImageFileWriter;

use crate::composition::EquipmentSheetPicture;

/// An inventory sheet composed from a tree's items.
#[derive(Clone, Debug)]
pub struct EquipmentSheet {
  pub image: RgbaImage,
  /// What became of each slot, in the order the configs declare their first items.
  pub pictures: Vec<EquipmentSheetPicture>,
}

impl EquipmentSheet {
  /// What an inventory sheet is written as, which every X-Ray renderer reads.
  pub const FORMAT: ImageFormat = ImageFormat::BC3RgbaUnorm;

  /// Requires `path` to name a file a sheet is written as, a `.dds` or a `.png`, which a caller asks before it makes
  /// one for it.
  ///
  /// # Errors
  ///
  /// Returns an error when it names another.
  pub fn require_format(path: &Path) -> XrfResult {
    if XrayExtension::Dds.matches_path(path) || XrayExtension::Png.matches_path(path) {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "A sheet is written as .dds or .png, not '{}'",
      format_path(path)
    )))
  }

  /// The sheet as the file `path` names: a `.dds` as the texture it is, a `.png` as a picture.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` names another kind of file ([`Self::require_format`]), or the sheet cannot be encoded.
  pub fn encode(&self, path: &Path) -> XrfResult<Vec<u8>> {
    Self::require_format(path)?;

    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(&self.image, Self::FORMAT, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      Ok(DdsPng::encode(&self.image)?.bytes)
    }
  }
}
