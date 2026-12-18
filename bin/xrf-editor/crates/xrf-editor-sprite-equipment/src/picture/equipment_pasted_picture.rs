use std::sync::Arc;

use bytes::Bytes;
use image::RgbaImage;
use xrf_dds::DdsPng;
use xrf_error::XrfResult;

/// A picture pasted over a slot, already the slot's pixels.
pub struct EquipmentPastedPicture {
  pub image: Arc<RgbaImage>,
  /// The picture as a PNG, served to the page as it is held.
  pub preview: Bytes,
}

impl EquipmentPastedPicture {
  /// # Errors
  ///
  /// Returns an error when the picture cannot be encoded.
  pub fn new(image: RgbaImage) -> XrfResult<Self> {
    Ok(Self {
      preview: Bytes::from(DdsPng::encode(&image)?.bytes),
      image: Arc::new(image),
    })
  }
}
