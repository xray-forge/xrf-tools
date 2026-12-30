use std::sync::Arc;

use bytes::Bytes;
use xrf_error::XrfResult;
use xrf_image::{PngFile, RgbaImage};

/// Picture pasted over a slot, already fitted to the slot's pixels.
pub struct EquipmentPastedPicture {
  pub image: Arc<RgbaImage>,
  /// The picture as a PNG for the page.
  pub preview: Bytes,
}

impl EquipmentPastedPicture {
  /// Encodes the preview of `image`.
  ///
  /// # Errors
  ///
  /// Returns an error when the picture cannot be encoded.
  pub fn new(image: RgbaImage) -> XrfResult<Self> {
    Ok(Self {
      preview: Bytes::from(PngFile::encode(&image)?.bytes),
      image: Arc::new(image),
    })
  }
}
