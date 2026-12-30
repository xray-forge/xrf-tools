use std::sync::Arc;

use bytes::Bytes;
use xrf_error::{XrfError, XrfResult};
use xrf_image::{PngFile, RgbaImage, imageops};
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
    match self {
      Self::Cut { png, rect } => {
        let sheet: RgbaImage = PngFile::decode(&png)?;

        if !rect.is_within(sheet.width(), sheet.height()) {
          return Err(XrfError::invalid(format!("{rect:?} does not lie on the sheet")));
        }

        Ok(imageops::crop_imm(&sheet, rect.x, rect.y, rect.width, rect.height).to_image())
      }
      Self::Whole { png } => PngFile::decode(&png),
      Self::Decoded { image } => Ok(RgbaImage::clone(&image)),
    }
  }
}
