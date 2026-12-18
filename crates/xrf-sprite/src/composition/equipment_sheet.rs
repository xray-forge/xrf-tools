use std::path::Path;
use std::sync::Arc;

use image::{GenericImage, GenericImageView, RgbaImage};
use xrf_dds::{DdsBasePatch, DdsPng, ImageFormat};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_math::Rect;
use xrf_texture::ImageFileWriter;

use crate::composition::{EquipmentSheetEntry, EquipmentSheetSize};

/// An inventory sheet composed from a tree's items, each slot an entry of its own, so one changes without the rest.
/// Its images are shared between clones.
#[derive(Clone, Debug)]
pub struct EquipmentSheet {
  /// Pixels a cell spans on it.
  pub density: u32,
  /// What the sheet held shows where no slot is, as large as the whole sheet and transparent in every slot.
  pub ground: Arc<RgbaImage>,
  /// In the order the configs declare their first items; no two in the same cells.
  pub entries: Vec<EquipmentSheetEntry>,
}

impl EquipmentSheet {
  /// What an inventory sheet is written as, which every X-Ray renderer reads.
  pub const FORMAT: ImageFormat = ImageFormat::BC3RgbaUnorm;

  /// The sheet with its ground cut or extended from its top left to `size`, what it gains empty: a side whose whole
  /// cells stay keeps its pixels ([`EquipmentSheetSize::get_width`]).
  ///
  /// # Errors
  ///
  /// Returns an error when the ground cannot be copied onto the new canvas.
  pub fn resized(self, size: EquipmentSheetSize) -> XrfResult<Self> {
    let width: u32 = size.get_width(self.density, self.ground.width());
    let height: u32 = size.get_height(self.density, self.ground.height());

    if self.ground.dimensions() == (width, height) {
      return Ok(self);
    }

    let mut ground: RgbaImage = RgbaImage::new(width, height);

    ground
      .copy_from(
        &*self
          .ground
          .view(0, 0, self.ground.width().min(width), self.ground.height().min(height)),
        0,
        0,
      )
      .map_invalid_err()?;

    Ok(Self {
      ground: Arc::new(ground),
      ..self
    })
  }

  /// Its entries from the lowest to the topmost: slots may lie over each other, and what one of them kept never covers
  /// a new picture.
  pub fn iter_laid(&self) -> impl Iterator<Item = &EquipmentSheetEntry> {
    let (kept, shown): (Vec<_>, Vec<_>) = self.entries.iter().partition(|entry| entry.is_kept());

    kept.into_iter().chain(shown)
  }

  /// The sheet as one image: its entries laid on its ground.
  ///
  /// # Errors
  ///
  /// Returns an error when an entry lies off the sheet.
  pub fn flatten(&self) -> XrfResult<RgbaImage> {
    let mut image: RgbaImage = RgbaImage::clone(&self.ground);

    for entry in self.iter_laid() {
      let rect: Rect<u32> = entry.picture.cells.scaled(self.density);

      image.copy_from(&*entry.image, rect.x, rect.y).map_invalid_err()?;
    }

    Ok(image)
  }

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
    self.encode_painted(path, &[])
  }

  /// The sheet as [`Self::encode`] makes it, with `patches` painted over it once it is one image.
  ///
  /// # Errors
  ///
  /// As [`Self::encode`], and where a patch lies off the sheet.
  pub fn encode_painted(&self, path: &Path, patches: &[DdsBasePatch]) -> XrfResult<Vec<u8>> {
    Self::require_format(path)?;

    let image: RgbaImage = DdsBasePatch::paint(&self.flatten()?, patches)?;

    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(&image, Self::FORMAT, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      Ok(DdsPng::encode(&image)?.bytes)
    }
  }
}
