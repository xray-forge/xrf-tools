use std::path::Path;
use std::sync::Arc;

use xrf_dds::{DdsBasePatch, ImageFormat};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_image::{GenericImage, GenericImageView, PngFile, RgbaImage};
use xrf_math::Rect;
use xrf_texture::ImageFileWriter;

use crate::composition::{EquipmentSheetEntry, EquipmentSheetSize};

/// Inventory sheet composed from a tree's items, with an entry per slot so that one can change alone.
///
/// Clones share its images.
#[derive(Clone, Debug)]
pub struct EquipmentSheet {
  /// Pixels per cell.
  pub density: u32,
  /// Image of the whole sheet outside its slots, transparent in every slot.
  pub ground: Arc<RgbaImage>,
  /// Entries in the order the configs declare their first items; no two have the same cells.
  pub entries: Vec<EquipmentSheetEntry>,
}

impl EquipmentSheet {
  /// Format a sheet is written in, which every X-Ray renderer reads.
  pub const FORMAT: ImageFormat = ImageFormat::BC3RgbaUnorm;

  /// Returns the sheet with its ground cut or extended from the top left to `size`, leaving any new area empty.
  ///
  /// A side whose cell count stays keeps its pixels, as [`EquipmentSheetSize::get_width`] says.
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

  /// Iterates the entries from the lowest to the topmost; where slots overlap, a kept picture never covers a new one.
  pub fn iter_laid(&self) -> impl Iterator<Item = &EquipmentSheetEntry> {
    let (kept, shown): (Vec<_>, Vec<_>) = self.entries.iter().partition(|entry| entry.is_kept());

    kept.into_iter().chain(shown)
  }

  /// Returns the sheet as one image, its entries drawn over the ground.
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

  /// Requires `path` to name a `.dds` or a `.png`, the files a sheet can be written as.
  ///
  /// # Errors
  ///
  /// Returns an error when it names another kind of file.
  pub fn require_format(path: &Path) -> XrfResult {
    if XrayExtension::Dds.matches_path(path) || XrayExtension::Png.matches_path(path) {
      return Ok(());
    }

    Err(XrfError::invalid(format!(
      "A sheet is written as .dds or .png, not '{}'",
      format_path(path)
    )))
  }

  /// Encodes the sheet as the file `path` names: a texture for a `.dds`, a picture for a `.png`.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::require_format`] refuses `path`, or the sheet cannot be encoded.
  pub fn encode(&self, path: &Path) -> XrfResult<Vec<u8>> {
    self.encode_painted(path, &[])
  }

  /// Encodes the sheet as [`Self::encode`] does, with `patches` painted over the flattened image.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::encode`], and an error when a patch lies off the sheet.
  pub fn encode_painted(&self, path: &Path, patches: &[DdsBasePatch]) -> XrfResult<Vec<u8>> {
    Self::require_format(path)?;

    let image: RgbaImage = DdsBasePatch::paint(&self.flatten()?, patches)?;

    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(&image, Self::FORMAT, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      Ok(PngFile::encode(&image)?.bytes)
    }
  }
}
