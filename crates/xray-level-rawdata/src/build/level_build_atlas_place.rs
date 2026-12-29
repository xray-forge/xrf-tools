use xrf_math::Vector2d;

/// Place of a texture in an atlas, its corner and size as fractions of the atlas.
///
/// A rotated texture was turned a quarter to fit, its rows becoming the atlas's columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelBuildAtlasPlace {
  pub(crate) offset: Vector2d,
  pub(crate) scale: Vector2d,
  pub(crate) is_rotated: bool,
}

impl LevelBuildAtlasPlace {
  /// Moves a texture coordinate to the texture's place in the atlas (`MergedTextureRemapUV`).
  pub(crate) fn remap(&self, u: f32, v: f32) -> (f32, f32) {
    let (u, v) = if self.is_rotated { (v, u) } else { (u, v) };

    (self.scale.x * u + self.offset.x, self.scale.y * v + self.offset.y)
  }

  /// Moves a coordinate in the atlas back into the texture, undoing [`Self::remap`]; the scale must not be zero.
  pub(crate) fn restore(&self, u: f32, v: f32) -> (f32, f32) {
    let (u, v) = ((u - self.offset.x) / self.scale.x, (v - self.offset.y) / self.scale.y);

    if self.is_rotated { (v, u) } else { (u, v) }
  }
}
