use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::encode::dds_image_squares::DdsImageSquares;

/// Difference of one image from another.
///
/// The figures are relative to the reference. When that was decoded from a lossy format, they show only the loss added
/// on top of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DdsImageDifference {
  /// Root mean square error per channel, in eight-bit units.
  pub channel_rmse: [f64; Self::CHANNELS],
  /// Root mean square error over every channel at once.
  pub rmse: f64,
  /// Peak signal-to-noise ratio in decibels, or `None` for identical images, whose ratio is infinite.
  pub psnr: Option<f64>,
}

impl DdsImageDifference {
  /// Channels of a pixel, in the order of the per-channel figures.
  pub const CHANNELS: usize = 4;

  /// Compares two images of the same size, pixel for pixel.
  ///
  /// # Errors
  ///
  /// Returns an error when the images differ in size or have no pixels.
  pub fn between(reference: &RgbaImage, candidate: &RgbaImage) -> XrfResult<Self> {
    if reference.dimensions() != candidate.dimensions() {
      return Err(XrfError::invalid(format!(
        "Cannot compare images of different sizes: {}x{} against {}x{}",
        reference.width(),
        reference.height(),
        candidate.width(),
        candidate.height()
      )));
    }

    DdsImageSquares::of(reference.as_raw(), candidate.as_raw()).finish()
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfResult;
  use xrf_image::{Rgba, RgbaImage};

  use super::DdsImageDifference;

  fn filled(width: u32, height: u32, pixel: [u8; 4]) -> RgbaImage {
    RgbaImage::from_pixel(width, height, Rgba(pixel))
  }

  #[test]
  fn two_identical_images_differ_by_nothing_and_have_no_ratio() -> XrfResult {
    let difference: DdsImageDifference =
      DdsImageDifference::between(&filled(4, 4, [10, 20, 30, 40]), &filled(4, 4, [10, 20, 30, 40]))?;

    assert_eq!(difference.channel_rmse, [0.0; 4]);
    assert_eq!(difference.rmse, 0.0);
    assert_eq!(difference.psnr, None);

    Ok(())
  }

  #[test]
  fn reports_the_error_of_each_channel_apart() -> XrfResult {
    // Every pixel differs by 3 in red and 4 in green, so each channel's error is that amount exactly.
    let difference: DdsImageDifference =
      DdsImageDifference::between(&filled(8, 8, [10, 20, 30, 40]), &filled(8, 8, [13, 16, 30, 40]))?;

    assert_eq!(difference.channel_rmse, [3.0, 4.0, 0.0, 0.0]);

    // Over all four channels: `sqrt((9 + 16 + 0 + 0) / 4)`.
    assert!(
      (difference.rmse - 2.5).abs() < 1e-9,
      "unexpected rmse {}",
      difference.rmse
    );

    // `20 log10(255 / 2.5)`.
    let psnr: f64 = difference.psnr.expect("Expect a ratio where the images differ");

    assert!(
      (psnr - 20.0 * (255.0_f64 / 2.5).log10()).abs() < 1e-9,
      "unexpected psnr {psnr}"
    );

    Ok(())
  }

  #[test]
  fn refuses_a_comparison_that_would_mean_nothing() {
    assert!(DdsImageDifference::between(&filled(4, 4, [0; 4]), &filled(4, 8, [0; 4])).is_err());
    assert!(DdsImageDifference::between(&RgbaImage::new(0, 0), &RgbaImage::new(0, 0)).is_err());
  }
}
