use std::sync::Arc;

use bytes::Bytes;
use image::{ImageFormat, RgbaImage, imageops};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_math::Rect;

/// Picture to copy, in the form it is held.
pub(crate) enum CopiedPicture {
  /// Rectangle of a PNG, in pixels.
  Cut { png: Bytes, rect: Rect<u32> },
  /// Whole PNG.
  Whole { png: Bytes },
  /// Decoded pixels.
  Decoded { image: Arc<RgbaImage> },
}

impl CopiedPicture {
  /// Returns the picture's pixels.
  ///
  /// # Errors
  ///
  /// Returns an error when a PNG cannot be decoded, or the rectangle lies off it.
  pub(crate) fn decode(self) -> XrfResult<RgbaImage> {
    let read = |png: &[u8]| -> XrfResult<RgbaImage> {
      Ok(
        image::load_from_memory_with_format(png, ImageFormat::Png)
          .map_invalid_err()?
          .into_rgba8(),
      )
    };

    match self {
      Self::Cut { png, rect } => {
        let sheet: RgbaImage = read(&png)?;

        if !rect.is_within(sheet.width(), sheet.height()) {
          return Err(XrfError::invalid(format!("{rect:?} does not lie on the sheet")));
        }

        Ok(imageops::crop_imm(&sheet, rect.x, rect.y, rect.width, rect.height).to_image())
      }
      Self::Whole { png } => read(&png),
      Self::Decoded { image } => Ok(RgbaImage::clone(&image)),
    }
  }
}
