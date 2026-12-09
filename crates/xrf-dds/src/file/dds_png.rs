use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder, RgbaImage};
use xrf_error::{XrfError, XrfResult};

/// A picture encoded as PNG, with the size it was encoded at: a DDS level as [`crate::DdsFile::to_png`] gives it, or
/// any picture a caller writes as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DdsPng {
  pub width: u32,
  pub height: u32,
  pub bytes: Vec<u8>,
}

impl DdsPng {
  /// `image` encoded as an RGBA PNG.
  ///
  /// # Errors
  ///
  /// Returns an error when the PNG encoder refuses the pixels.
  pub fn encode(image: &RgbaImage) -> XrfResult<Self> {
    let mut bytes: Vec<u8> = Vec::new();

    PngEncoder::new(&mut bytes)
      .write_image(image.as_raw(), image.width(), image.height(), ExtendedColorType::Rgba8)
      .map_err(|error| XrfError::invalid(format!("Failed to encode a picture as PNG: {error}.")))?;

    Ok(Self {
      width: image.width(),
      height: image.height(),
      bytes,
    })
  }
}
