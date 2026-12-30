use std::borrow::Cow;

use arboard::{Clipboard, ImageData};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

/// System clipboard's pictures as RGBA pixels, so a copy pasted back is identical.
pub(crate) struct SystemClipboard;

impl SystemClipboard {
  /// Reads the picture on the clipboard.
  ///
  /// # Errors
  ///
  /// Returns an error when the clipboard holds no picture or cannot be read.
  pub(crate) fn read_picture() -> XrfResult<RgbaImage> {
    let data: ImageData<'static> = Self::open()?.get_image().map_err(|error| match error {
      arboard::Error::ContentNotAvailable => XrfError::not_found("The clipboard holds no picture"),
      error => XrfError::invalid(format!("The clipboard could not be read: {error}")),
    })?;
    let too_large = |_| XrfError::invalid("The clipboard's picture is too large");
    let width: u32 = u32::try_from(data.width).map_err(too_large)?;
    let height: u32 = u32::try_from(data.height).map_err(too_large)?;

    RgbaImage::from_raw(width, height, data.bytes.into_owned())
      .ok_or_else(|| XrfError::invalid("The clipboard's picture has fewer pixels than its size"))
  }

  /// Replaces the clipboard's content with `image`.
  ///
  /// # Errors
  ///
  /// Returns an error when the clipboard cannot be written.
  pub(crate) fn write_picture(image: &RgbaImage) -> XrfResult {
    Self::open()?
      .set_image(ImageData {
        width: image.width() as usize,
        height: image.height() as usize,
        bytes: Cow::Borrowed(image.as_raw()),
      })
      .map_err(|error| XrfError::invalid(format!("The clipboard could not be written: {error}")))
  }

  fn open() -> XrfResult<Clipboard> {
    Clipboard::new().map_err(|error| XrfError::invalid(format!("The clipboard could not be opened: {error}")))
  }
}
