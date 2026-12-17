use std::io::Cursor;
use std::time::Duration;

use png::{
  BitDepth, ColorType, Compression, Decoder, Encoder, OutputInfo, Reader, SrgbRenderingIntent, Transformations, Writer,
};
use xrf_game_overlay::OverlayImage;
use xrf_game_server::GameSaveFrame;
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy};

use crate::render::game_view::GameView;

/// A save's thumbnail: the frame shown at the save, shrunk by a whole factor to about `WIDTH` pixels across,
/// each pixel the mean of the block it stands for, and written as PNG.
pub(crate) struct GameSaveThumbnail;

impl GameSaveThumbnail {
  /// Width a thumbnail shrinks toward, from at most twice as wide.
  pub(crate) const WIDTH: u32 = 320;

  /// Creates the frame a save of the game `view` shows takes as its thumbnail: called on the save's thread, it asks
  /// for the view's next frame, waits for it the time it is given and encodes it.
  pub(crate) fn create_frame(view: &GameView) -> GameSaveFrame {
    let screenshot = view.share_screenshot();

    Box::new(move |wait: Duration| match screenshot().recv_timeout(wait) {
      Ok(copy) => copy
        .and_then(RenderCaptureCopy::read)
        .map_err(|error| format!("the renderer read no frame back: {error}"))
        .and_then(|capture| Self::encode(&capture)),
      Err(_) => Err(String::from("no frame was drawn in time")),
    })
  }

  /// Encodes the thumbnail of `capture`, an RGBA frame.
  ///
  /// # Errors
  ///
  /// Returns why when the frame's pixels do not fill its size or the PNG does not encode.
  pub(crate) fn encode(capture: &RenderCapture) -> Result<Vec<u8>, String> {
    let (width, height): (u32, u32) = (capture.width, capture.height);

    if capture.pixels.len() as u64 != u64::from(width) * u64::from(height) * 4 || width == 0 || height == 0 {
      return Err(format!(
        "the frame's {} bytes do not fill its {width} x {height} pixels",
        capture.pixels.len()
      ));
    }

    let factor: u32 = (width / Self::WIDTH).max(1);
    let (small_width, small_height): (u32, u32) = (width / factor, (height / factor).max(1));
    let pixels: Vec<u8> = Self::shrink(&capture.pixels, width, factor, small_width, small_height);
    let mut png: Vec<u8> = Vec::new();
    let mut encoder: Encoder<'_, &mut Vec<u8>> = Encoder::new(&mut png, small_width, small_height);

    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);
    encoder.set_compression(Compression::Fast);

    let mut writer: Writer<&mut Vec<u8>> = encoder
      .write_header()
      .map_err(|error| format!("the thumbnail cannot be encoded: {error}"))?;

    writer
      .write_image_data(&pixels)
      .and_then(|()| writer.finish())
      .map_err(|error| format!("the thumbnail cannot be encoded: {error}"))?;

    Ok(png)
  }

  /// Decodes the PNG thumbnail `png` as the saves window shows it.
  ///
  /// # Errors
  ///
  /// Returns why when `png` does not decode or is not 8-bit RGBA, as [`Self::encode`] writes it.
  pub(crate) fn decode(png: &[u8]) -> Result<OverlayImage, String> {
    let mut decoder: Decoder<Cursor<&[u8]>> = Decoder::new(Cursor::new(png));

    decoder.set_transformations(Transformations::normalize_to_color8());

    let mut reader: Reader<Cursor<&[u8]>> = decoder
      .read_info()
      .map_err(|error| format!("the thumbnail does not decode: {error}"))?;
    let mut rgba: Vec<u8> = vec![0; reader.output_buffer_size().ok_or("the thumbnail is too large")?];
    let info: OutputInfo = reader
      .next_frame(&mut rgba)
      .map_err(|error| format!("the thumbnail does not decode: {error}"))?;

    if info.color_type != ColorType::Rgba || info.bit_depth != BitDepth::Eight {
      return Err(format!(
        "the thumbnail is {:?} at {:?} bits, not 8-bit RGBA",
        info.color_type, info.bit_depth
      ));
    }

    rgba.truncate(info.buffer_size());

    Ok(OverlayImage {
      width: info.width,
      height: info.height,
      rgba,
    })
  }

  /// Averages each `factor` square block of the `width` pixels wide RGBA `pixels` into one pixel of the result.
  fn shrink(pixels: &[u8], width: u32, factor: u32, small_width: u32, small_height: u32) -> Vec<u8> {
    let mut small: Vec<u8> = Vec::with_capacity((small_width * small_height * 4) as usize);
    let count: u32 = factor * factor;

    for y in 0..small_height {
      for x in 0..small_width {
        let mut sums: [u32; 4] = [0; 4];

        for row in y * factor..(y + 1) * factor {
          let start: usize = ((row * width + x * factor) * 4) as usize;

          for pixel in pixels[start..start + (factor * 4) as usize].as_chunks::<4>().0 {
            for (sum, channel) in sums.iter_mut().zip(pixel) {
              *sum += u32::from(*channel);
            }
          }
        }

        small.extend(sums.map(|sum| ((sum + count / 2) / count) as u8));
      }
    }

    small
  }
}
