use image::RgbaImage;
use xrf_dds::ImageFormat;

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
}
