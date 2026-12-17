use std::path::Path;
use std::sync::Arc;

use image::{GenericImage, RgbaImage};
use xrf_dds::{DdsPng, ImageFormat};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_math::Rect;
use xrf_texture::ImageFileWriter;

use crate::composition::EquipmentSheetEntry;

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

  /// Its entries from the lowest to the topmost: slots may lie over each other, and what one of them kept never covers
  /// a new picture.
  pub fn iter_laid(&self) -> impl Iterator<Item = &EquipmentSheetEntry> {
    let (kept, shown): (Vec<_>, Vec<_>) = self.entries.iter().partition(|entry| entry.is_kept());

    kept.into_iter().chain(shown)
  }

  /// Puts `entry` in place of the one in its cells.
  ///
  /// # Errors
  ///
  /// Returns an error when the sheet has none there.
  pub fn replace(&mut self, entry: EquipmentSheetEntry) -> XrfResult {
    let held: &mut EquipmentSheetEntry = self
      .entries
      .iter_mut()
      .find(|held| held.picture.cells == entry.picture.cells)
      .ok_or_else(|| XrfError::invalid(format!("The sheet has no slot of {:?}", entry.picture.cells)))?;

    *held = entry;

    Ok(())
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
    Self::require_format(path)?;

    let image: RgbaImage = self.flatten()?;

    if XrayExtension::Dds.matches_path(path) {
      ImageFileWriter::encode_dds(&image, Self::FORMAT, ImageFileWriter::UI_MIPMAPS)?.write_to_bytes()
    } else {
      Ok(DdsPng::encode(&image)?.bytes)
    }
  }
}
