use xrf_image::RgbaImage;

/// Single plane of bytes, as the SDK's bump converter reads it; coordinates off the edge wrap.
pub(crate) struct GreyPlane {
  pub(crate) width: u32,
  pub(crate) height: u32,
  bytes: Vec<u8>,
}

impl GreyPlane {
  /// Factor from a byte to a height in the convolver, `byte_to_float` (`NVI_Convolution.cpp`).
  const BYTE_TO_FLOAT: f32 = 1.0 / 255.0;

  /// Creates the plane the SDK differentiates, `AverageRGBToAlpha` (`NVI_Image.cpp`): the mean of red, green and blue,
  /// truncated to a byte.
  pub(crate) fn from_rgb_average(image: &RgbaImage) -> Self {
    Self::from_pixels(image, |[red, green, blue, _]| {
      ((f32::from(red) + f32::from(green) + f32::from(blue)) / 3.0) as u8
    })
  }

  /// Creates a plane from one channel of an image.
  pub(crate) fn from_channel(image: &RgbaImage, channel: usize) -> Self {
    Self::from_pixels(image, |pixel| pixel[channel])
  }

  /// Creates a plane of one byte everywhere.
  pub(crate) fn filled(width: u32, height: u32, byte: u8) -> Self {
    Self {
      width,
      height,
      bytes: vec![byte; width as usize * height as usize],
    }
  }

  /// Returns the byte at a coordinate, wrapped to the opposite edge when outside the image.
  pub(crate) fn get_wrapped(&self, x: i64, y: i64) -> u8 {
    let x: usize = x.rem_euclid(i64::from(self.width)) as usize;
    let y: usize = y.rem_euclid(i64::from(self.height)) as usize;

    self.bytes[y * self.width as usize + x]
  }

  /// Returns one row's bytes, wrapped to the opposite edge when outside the image.
  pub(crate) fn get_row_wrapped(&self, y: i64) -> &[u8] {
    let y: usize = y.rem_euclid(i64::from(self.height)) as usize;

    &self.bytes[y * self.width as usize..][..self.width as usize]
  }

  /// Converts a byte to `0..=1`, as the convolver does.
  pub(crate) fn normalize_byte(byte: u8) -> f32 {
    f32::from(byte) * Self::BYTE_TO_FLOAT
  }

  /// Returns every byte, row by row.
  pub(crate) fn get_bytes(&self) -> &[u8] {
    &self.bytes
  }

  /// Returns the mean of every byte, in the `0..=1` range of a gloss.
  ///
  /// It sums in `f64`, where the SDK uses `f32`. An `f32` total drifts on a large texture: two million texels of 0.6
  /// average to 0.613, which would make the gloss verdict depend on the texture's size.
  pub(crate) fn average(&self) -> f32 {
    (self.bytes.iter().map(|byte| f64::from(*byte)).sum::<f64>() / self.bytes.len() as f64 / 255.0) as f32
  }

  fn from_pixels(image: &RgbaImage, byte: impl Fn([u8; 4]) -> u8) -> Self {
    Self {
      width: image.width(),
      height: image.height(),
      bytes: image.pixels().map(|pixel| byte(pixel.0)).collect(),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_image::{Rgba, RgbaImage};

  use super::GreyPlane;

  #[test]
  fn the_average_does_not_drift_over_a_texture_sized_plane() {
    // Two million texels, which summed in `f32` would average to 0.613 instead of 0.6.
    let plane: GreyPlane = GreyPlane::filled(1024, 2048, 153);

    assert!(
      (plane.average() - 153.0 / 255.0).abs() < 1e-5,
      "expected the mean to stay put, got {}",
      plane.average()
    );
  }

  #[test]
  fn a_plane_reads_the_average_of_the_colour_channels_truncated_as_the_sdk_stores_it() {
    // `(10 + 10 + 11) / 3` is 10.33, stored as the byte 10.
    let image: RgbaImage = RgbaImage::from_pixel(2, 2, Rgba([10, 10, 11, 255]));

    assert_eq!(GreyPlane::from_rgb_average(&image).get_wrapped(0, 0), 10);
    assert_eq!(GreyPlane::from_channel(&image, 2).get_wrapped(-1, -1), 11);
  }
}
