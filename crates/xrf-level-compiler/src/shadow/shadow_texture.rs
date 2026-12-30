use xrf_image::GrayImage;
use xrf_math::Vector2d;

/// Alpha of a texture as the SDK's compilers read it, one byte a texel, top row first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShadowTexture {
  /// Name of the texture in `build.prj`, cut at the first dot and lowercased, such as `trees\trees_elka`.
  pub name: String,
  pub alpha: GrayImage,
}

impl ShadowTexture {
  /// Returns the alpha at `coordinates` in 0..1, from the nearest wrapped texel (`getLastRP_Scale`).
  pub(crate) fn get_opacity(&self, coordinates: Vector2d) -> f32 {
    let column: u32 = Self::get_texel(coordinates.x, self.alpha.width());
    let row: u32 = Self::get_texel(coordinates.y, self.alpha.height());

    f32::from(self.alpha.get_pixel(column, row).0[0]) / 255.0
  }

  /// Returns the wrapped texel nearest to `coordinate` along a side of `size` texels.
  ///
  /// The SDK takes the remainder of an `int` by the `u32` size, so a negative texel wraps as its two's complement. That
  /// equals a Euclidean remainder only for a power-of-two side.
  fn get_texel(coordinate: f32, size: u32) -> u32 {
    let texel: i32 = (coordinate * size as f32 + 0.5).floor() as i32;

    texel.cast_unsigned() % size
  }
}
