use std::sync::Arc;

use xrf_image::RgbaImage;
use xrf_math::Rect;

use crate::composition::{EquipmentSheetPicture, EquipmentSheetSlot, SheetSlotContent};

/// Slot of a composed sheet with its image.
#[derive(Clone, Debug)]
pub struct EquipmentSheetEntry {
  pub picture: EquipmentSheetPicture,
  /// Image of the slot's cells at the sheet's density.
  pub image: Arc<RgbaImage>,
}

impl EquipmentSheetEntry {
  /// Returns whether the slot keeps what it showed before rather than a picture of one of its items.
  pub fn is_kept(&self) -> bool {
    matches!(self.picture.content, SheetSlotContent::Kept { .. })
  }

  /// Returns whether the entry shows what `slot` would be given, as [`EquipmentSheetPicture::is_composed_as`].
  pub fn is_composed_as(&self, slot: &EquipmentSheetSlot<'_>) -> bool {
    self.picture.is_composed_as(slot)
  }

  /// Returns the entry with the same image, moved to `cells` of the same size.
  pub fn laid_in(&self, cells: Rect<u32>) -> Self {
    let mut laid: Self = self.clone();

    laid.picture.cells = cells;
    laid
  }
}
