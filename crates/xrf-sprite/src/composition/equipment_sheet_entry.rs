use std::sync::Arc;

use image::RgbaImage;

use crate::composition::{EquipmentSheetPicture, SheetSlotContent};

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
}
