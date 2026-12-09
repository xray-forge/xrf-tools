use image::imageops::FilterType;
use image::{ImageBuffer, Rgba, RgbaImage, imageops};
use xrf_job::parallel::prelude::*;

/// Reduces what a capture drew larger than its pixels by Lanczos, as `CDemoRecord` resamples.
///
/// The rows are reduced in bands over the caller's pool, each from the rows its filter reaches alone. A band weighs the
/// same pixels alike as the whole would, so the picture is the same, and what holds them as floats stays a band a
/// thread rather than the whole drawing.
pub(crate) struct CaptureReducer;

impl CaptureReducer {
  /// Reduced rows a band makes.
  const BAND: u32 = 32;

  /// Reduced rows the filter reads past the one it makes: Lanczos's three lobes.
  const REACH: u32 = 3;

  /// `drawn` at a `supersampling`th of its pixels on each side, which divides both.
  pub(crate) fn reduce(drawn: &RgbaImage, supersampling: u32) -> RgbaImage {
    let (width, height): (u32, u32) = (drawn.width() / supersampling, drawn.height() / supersampling);
    let (row, drawn_row): (usize, usize) = (width as usize * 4, drawn.width() as usize * 4);
    let mut reduced: RgbaImage = RgbaImage::new(width, height);

    reduced
      .par_chunks_mut((row * Self::BAND as usize).max(1))
      .enumerate()
      .for_each(|(band, pixels)| {
        let first: u32 = band as u32 * Self::BAND;
        let top: u32 = first.saturating_sub(Self::REACH);
        let bottom: u32 = (first + Self::BAND + Self::REACH).min(height);
        let rows: &[u8] =
          &drawn.as_raw()[(top * supersampling) as usize * drawn_row..(bottom * supersampling) as usize * drawn_row];

        // The rows always fill what they are read as.
        if let Some(rows) =
          ImageBuffer::<Rgba<u8>, &[u8]>::from_raw(drawn.width(), (bottom - top) * supersampling, rows)
        {
          let made: RgbaImage = imageops::resize(&rows, width, bottom - top, FilterType::Lanczos3);
          let skipped: usize = (first - top) as usize * row;

          pixels.copy_from_slice(&made.as_raw()[skipped..skipped + pixels.len()]);
        }
      });

    reduced
  }
}

#[cfg(test)]
mod tests {
  use image::imageops::FilterType;
  use image::{Rgba, RgbaImage, imageops};

  use super::CaptureReducer;

  #[test]
  fn reduces_in_bands_to_the_picture_reduced_whole() {
    // Two whole bands and a part of one, its edges sharp everywhere.
    let (width, height): (u32, u32) = (17, CaptureReducer::BAND * 2 + 5);

    for supersampling in [2, 3, 4] {
      let drawn: RgbaImage = RgbaImage::from_fn(width * supersampling, height * supersampling, |x, y| {
        let noise: [u8; 4] = (x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77))
          .wrapping_mul(0xC2B2_AE3D)
          .to_le_bytes();

        Rgba(noise)
      });

      assert!(
        CaptureReducer::reduce(&drawn, supersampling) == imageops::resize(&drawn, width, height, FilterType::Lanczos3),
        "drawn {supersampling} times over"
      );
    }
  }
}
