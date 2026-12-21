use std::sync::Arc;

use image::RgbaImage;
use xrf_math::Rect;

use crate::composition::{EquipmentSheetPicture, EquipmentSheetSlot, SheetSlotContent};

/// One slot of a composed sheet with the image it shows.
#[derive(Clone, Debug)]
pub struct EquipmentSheetEntry {
  pub picture: EquipmentSheetPicture,
  /// As many pixels as its cells span at the sheet's density.
  pub image: Arc<RgbaImage>,
}

impl EquipmentSheetEntry {
  /// Whether it shows what its slot did before rather than a picture of one of its items.
  pub fn is_kept(&self) -> bool {
    matches!(self.picture.content, SheetSlotContent::Kept { .. })
  }

  /// Whether it shows what `slot` would be given, as [`EquipmentSheetPicture::is_composed_as`] says.
  pub fn is_composed_as(&self, slot: &EquipmentSheetSlot<'_>) -> bool {
    self.picture.is_composed_as(slot)
  }

  /// It laid in `cells`, as large as its own, with the same image.
  pub fn laid_in(&self, cells: Rect<u32>) -> Self {
    let mut laid: Self = self.clone();

    laid.picture.cells = cells;
    laid
  }
}
