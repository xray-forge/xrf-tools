use std::time::Duration;

use xrf_game_overlay::OverlayImage;
use xrf_game_server::GameSaveFrame;
use xrf_image::{PngEncoder, PngFile};
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy};

use crate::render::game_view::GameView;

/// Thumbnail of a save: the frame shown at the save, averaged down by a whole factor to about `WIDTH` pixels across, as
/// PNG.
pub(crate) struct GameSaveThumbnail;

impl GameSaveThumbnail {
  /// Target width in pixels; a frame less than twice as wide keeps its size.
  pub(crate) const WIDTH: u32 = 320;

  /// Creates the thumbnail source of a save of the game `view` shows.
  ///
  /// It is called on the save's thread, where it requests the view's next frame, waits for it up to the given time and
  /// encodes it.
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
  /// Returns the reason when the frame's pixels do not fill its size or the PNG does not encode.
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

    PngEncoder::new()
      .with_srgb()
      .encode(&pixels, small_width, small_height)
      .map(|png| png.bytes)
      .map_err(|error| format!("the thumbnail cannot be encoded: {error}"))
  }

  /// Decodes the PNG thumbnail `png` for the saves window.
  ///
  /// # Errors
  ///
  /// Returns the reason when `png` does not decode.
  pub(crate) fn decode(png: &[u8]) -> Result<OverlayImage, String> {
    PngFile::decode(png)
      .map(|image| OverlayImage {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
      })
      .map_err(|error| format!("the thumbnail cannot be read: {error}"))
  }

  /// Averages each `factor` by `factor` block of the RGBA `pixels`, `width` pixels wide, into one pixel.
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
