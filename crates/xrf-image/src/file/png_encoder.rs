use png::{BitDepth, ColorType, Encoder, EncodingError, SrgbRenderingIntent, Writer};
use xrf_error::{MapXrfErr, XrfError, XrfResult};

use crate::file::{PngCompression, PngFile};

/// Encoder of 8-bit RGBA pixels as a PNG.
#[derive(Clone, Debug, Default)]
pub struct PngEncoder<'a> {
  compression: PngCompression,
  is_srgb: bool,
  text: Option<PngText<'a>>,
}

/// Text chunk of a PNG.
#[derive(Clone, Copy, Debug)]
struct PngText<'a> {
  keyword: &'a str,
  text: &'a str,
}

impl<'a> PngEncoder<'a> {
  /// Creates an encoder with fast compression, no sRGB tag and no text.
  pub fn new() -> Self {
    Self::default()
  }

  /// Sets the compression level.
  #[must_use]
  pub fn with_compression(mut self, compression: PngCompression) -> Self {
    self.compression = compression;
    self
  }

  /// Tags the pixels as sRGB.
  #[must_use]
  pub fn with_srgb(mut self) -> Self {
    self.is_srgb = true;
    self
  }

  /// Sets the one UTF-8 text chunk (`iTXt`), read back with [`PngFile::read_text`].
  #[must_use]
  pub fn with_text(mut self, keyword: &'a str, text: &'a str) -> Self {
    self.text = Some(PngText { keyword, text });
    self
  }

  /// Encodes `pixels`, `width` by `height` RGBA, top row first.
  ///
  /// # Errors
  ///
  /// Returns an error when the pixels do not fill the size, a side is zero, or the keyword is not a valid one.
  pub fn encode(&self, pixels: &[u8], width: u32, height: u32) -> XrfResult<PngFile> {
    if pixels.len() as u64 != u64::from(width) * u64::from(height) * 4 {
      return Err(XrfError::invalid(format!(
        "{} bytes do not fill a picture of {width} x {height} pixels",
        pixels.len()
      )));
    }

    let bytes: Vec<u8> = self.write(pixels, width, height).map_invalid_err()?;

    Ok(PngFile { width, height, bytes })
  }

  fn write(&self, pixels: &[u8], width: u32, height: u32) -> Result<Vec<u8>, EncodingError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut encoder: Encoder<'_, &mut Vec<u8>> = Encoder::new(&mut bytes, width, height);

    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(self.compression.into());

    if self.is_srgb {
      encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);
    }

    if let Some(PngText { keyword, text }) = self.text {
      encoder.add_itxt_chunk(keyword.to_owned(), text.to_owned())?;
    }

    let mut writer: Writer<&mut Vec<u8>> = encoder.write_header()?;

    writer.write_image_data(pixels)?;
    writer.finish()?;

    Ok(bytes)
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;

  use png::Decoder;

  use super::PngEncoder;
  use crate::RgbaImage;
  use crate::file::{PngCompression, PngFile};

  fn gradient() -> RgbaImage {
    RgbaImage::from_fn(33, 17, |x, y| {
      crate::Rgba([(x * 7) as u8, (y * 11) as u8, (x ^ y) as u8, 255 - (x * y) as u8])
    })
  }

  fn is_srgb(png: &PngFile) -> bool {
    Decoder::new(Cursor::new(png.bytes.as_slice()))
      .read_info()
      .expect("a PNG header")
      .info()
      .srgb
      .is_some()
  }

  #[test]
  fn every_setting_keeps_the_pixels() {
    let picture: RgbaImage = gradient();

    for compression in [PngCompression::Fast, PngCompression::Balanced] {
      let png: PngFile = PngEncoder::new()
        .with_compression(compression)
        .with_srgb()
        .with_text("key", "значення")
        .encode(picture.as_raw(), 33, 17)
        .expect("the picture encodes");

      assert_eq!((png.width, png.height), (33, 17));
      assert_eq!(PngFile::decode(&png.bytes).expect("the PNG decodes"), picture);
      assert_eq!(PngFile::read_text(&png.bytes, "key").as_deref(), Some("значення"));
      assert!(is_srgb(&png));
    }
  }

  #[test]
  fn tags_nothing_unasked() {
    let png: PngFile = PngFile::encode(&gradient()).expect("the picture encodes");

    assert!(!is_srgb(&png));
    assert_eq!(PngFile::read_text(&png.bytes, "key"), None);
  }

  #[test]
  fn refuses_pixels_that_do_not_fill_the_size() {
    assert!(PngEncoder::new().encode(&[0; 15], 2, 2).is_err());
    assert!(PngEncoder::new().encode(&[], 0, 0).is_err());
  }
}
