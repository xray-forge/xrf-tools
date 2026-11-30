#[cfg(test)]
use std::io::Cursor;

use png::{BitDepth, ColorType, Compression, Encoder, SrgbRenderingIntent, Writer};
#[cfg(test)]
use png::{Decoder, Reader};
use serde_json::Value;

/// A screenshot's PNG: 8-bit RGBA as the renderer reads the frame back, display-encoded and tagged sRGB, with what it
/// shows as one UTF-8 text chunk (`iTXt`) under the keyword `xrf-game` holding the metadata's JSON, so the file carries
/// it wherever it is copied. Any PNG reader shows the chunk, and the tests read it back.
pub(crate) struct GameScreenshotPng;

impl GameScreenshotPng {
  /// The keyword the metadata's text chunk is written under.
  pub(crate) const KEYWORD: &'static str = "xrf-game";

  /// `pixels`, `width` by `height` RGBA, encoded at `compression` with `metadata`'s JSON in its text chunk.
  ///
  /// # Errors
  ///
  /// Returns why it cannot be encoded: pixels that do not fill the size, or the encoder's own failure.
  pub(crate) fn encode(
    pixels: &[u8],
    width: u32,
    height: u32,
    metadata: &Value,
    compression: Compression,
  ) -> Result<Vec<u8>, String> {
    let expected: u64 = u64::from(width) * u64::from(height) * 4;

    if pixels.len() as u64 != expected {
      return Err(format!(
        "the frame's {} bytes do not fill its {width} x {height} pixels",
        pixels.len()
      ));
    }

    let mut png: Vec<u8> = Vec::new();
    let mut encoder: Encoder<'_, &mut Vec<u8>> = Encoder::new(&mut png, width, height);

    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);
    encoder.set_compression(compression);
    encoder
      .add_itxt_chunk(String::from(Self::KEYWORD), metadata.to_string())
      .map_err(|error| format!("the metadata cannot be written: {error}"))?;

    let mut writer: Writer<&mut Vec<u8>> = encoder
      .write_header()
      .map_err(|error| format!("the screenshot cannot be encoded: {error}"))?;

    writer
      .write_image_data(pixels)
      .and_then(|()| writer.finish())
      .map_err(|error| format!("the screenshot cannot be encoded: {error}"))?;

    Ok(png)
  }

  /// The metadata the PNG `bytes` carry under [`Self::KEYWORD`], none where they carry none or are no PNG.
  #[cfg(test)]
  pub(crate) fn read_metadata(bytes: &[u8]) -> Option<Value> {
    let reader: Reader<Cursor<&[u8]>> = Decoder::new(Cursor::new(bytes)).read_info().ok()?;
    let text: String = reader
      .info()
      .utf8_text
      .iter()
      .find(|chunk| chunk.keyword == Self::KEYWORD)?
      .get_text()
      .ok()?;

    serde_json::from_str(&text).ok()
  }

  /// Whether the PNG `bytes` are tagged as display-encoded sRGB.
  #[cfg(test)]
  pub(crate) fn is_srgb(bytes: &[u8]) -> bool {
    Decoder::new(Cursor::new(bytes))
      .read_info()
      .is_ok_and(|reader| reader.info().srgb.is_some())
  }
}
