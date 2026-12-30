use xrf_image::imageops::FilterType;
use xrf_image::{ImageBuffer, Rgba, RgbaImage, imageops};
use xrf_job::parallel::prelude::*;

/// Downsamples a supersampled drawing with a Lanczos filter, as `CDemoRecord` does.
///
/// Bands of rows are reduced in parallel on the caller's pool, each reading only the rows its filter reaches. The
/// result equals a whole-picture reduction, and each thread holds only one band as floats.
pub(crate) struct CaptureReducer;

impl CaptureReducer {
  /// Reduced rows per band.
  const BAND: u32 = 32;

  /// Reduced rows the filter reads beyond each side of a band, the three lobes of Lanczos.
  const REACH: u32 = 3;

  /// Returns `drawn` reduced `supersampling` times on each side; the factor must divide both sides.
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

        // The row slice always has the size `from_raw` expects.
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
  use xrf_image::imageops::FilterType;
  use xrf_image::{Rgba, RgbaImage, imageops};

  use super::CaptureReducer;

  #[test]
  fn reduces_in_bands_to_the_picture_reduced_whole() {
    // Two whole bands and a partial one, with sharp edges everywhere.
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
