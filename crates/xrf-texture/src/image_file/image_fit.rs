use std::path::Path;

use image::imageops::FilterType;
use image::{DynamicImage, GenericImage, Rgba32FImage, RgbaImage};
use xrf_error::{MapXrfErr, XrfError, XrfResult};
use xrf_fs::format_path;

use crate::image_file::ImageAlpha;

/// Makes an image exactly the size something else needs it.
pub struct ImageFit;

impl ImageFit {
  /// Scale an image to the given bounds and centre it on a transparent canvas of exactly that size.
  ///
  /// Scaling preserves the aspect ratio, so an image whose proportions differ from the bounds ends up
  /// letterboxed rather than distorted. An image that already matches the bounds is returned untouched.
  ///
  /// # Errors
  ///
  /// Returns an error when scaling answers an image larger than the bounds.
  pub fn fit_to_bounds(
    image: RgbaImage,
    width: u32,
    height: u32,
    alpha: ImageAlpha,
    source: &Path,
  ) -> XrfResult<RgbaImage> {
    let (image_width, image_height): (u32, u32) = image.dimensions();

    if image_width == width && image_height == height {
      return Ok(image);
    }

    log::info!(
      "Rescaling image to bounds: {}x{} from {}x{} {}",
      width,
      height,
      image_width,
      image_height,
      format_path(source)
    );

    let rescaled: RgbaImage = Self::rescale(image, width, height, alpha);
    let (rescaled_width, rescaled_height): (u32, u32) = rescaled.dimensions();

    if rescaled_width == width && rescaled_height == height {
      return Ok(rescaled);
    }

    log::info!(
      "Re-center rescaled image to bounds: {}x{} from {}x{} {}",
      width,
      height,
      rescaled_width,
      rescaled_height,
      format_path(source)
    );

    let mut centered: RgbaImage = RgbaImage::new(width, height);

    if rescaled_width > width || rescaled_height > height {
      return Err(XrfError::invalid(format!(
        "Unexpected size {rescaled_width}x{rescaled_height} over {width}x{height} when rescaling"
      )));
    }

    centered
      .copy_from(&rescaled, (width - rescaled_width) / 2, (height - rescaled_height) / 2)
      .map_invalid_err()?;

    Ok(centered)
  }

  /// The image as large as the bounds let it be, its colours weighed by an alpha of [`ImageAlpha::Coverage`]: what is
  /// transparent would otherwise darken the edges beside it.
  fn rescale(image: RgbaImage, width: u32, height: u32, alpha: ImageAlpha) -> RgbaImage {
    let image: DynamicImage = DynamicImage::from(image);

    if alpha == ImageAlpha::Data {
      return image.resize(width, height, FilterType::Lanczos3).into_rgba8();
    }

    let mut weighed: Rgba32FImage = image.into_rgba32f();

    for pixel in weighed.pixels_mut() {
      let [red, green, blue, alpha] = pixel.0;

      pixel.0 = [red * alpha, green * alpha, blue * alpha, alpha];
    }

    let mut rescaled: Rgba32FImage = DynamicImage::from(weighed)
      .resize(width, height, FilterType::Lanczos3)
      .into_rgba32f();

    for pixel in rescaled.pixels_mut() {
      let [red, green, blue, alpha] = pixel.0;

      pixel.0 = if alpha > 0.0 {
        [red / alpha, green / alpha, blue / alpha, alpha].map(|channel| channel.clamp(0.0, 1.0))
      } else {
        [0.0; 4]
      };
    }

    DynamicImage::from(rescaled).into_rgba8()
  }
}

#[cfg(test)]
mod tests {
  use std::path::Path;

  use image::{Rgba, RgbaImage};

  use super::ImageFit;
  use crate::image_file::ImageAlpha;

  #[test]
  fn lends_no_colour_of_what_is_transparent() {
    let light: Rgba<u8> = Rgba([200, 100, 50, 255]);
    let image: RgbaImage = RgbaImage::from_fn(10, 10, |x, _| if x < 5 { light } else { Rgba([0; 4]) });

    for side in [5, 15] {
      let fitted: RgbaImage =
        ImageFit::fit_to_bounds(image.clone(), side, side, ImageAlpha::Coverage, Path::new("half"))
          .expect("the image is fitted");

      for pixel in fitted.pixels().filter(|pixel| pixel[3] > 16) {
        assert!(
          (0..3).all(|channel| pixel[channel] + 8 >= light[channel]),
          "{pixel:?} at {side} pixels is darker than the picture"
        );
      }
    }
  }

  #[test]
  fn keeps_the_colours_beside_an_alpha_that_is_data() {
    let image: RgbaImage = RgbaImage::from_pixel(8, 8, Rgba([200, 100, 50, 0]));
    let fitted: RgbaImage =
      ImageFit::fit_to_bounds(image, 4, 4, ImageAlpha::Data, Path::new("bump")).expect("the image is fitted");

    assert!(fitted.pixels().all(|pixel| *pixel == Rgba([200, 100, 50, 0])));
  }
}
