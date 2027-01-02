use xrf_math::glam::Vec3;

/// Sky of two cube textures, between which the sky's blend goes.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSkyCubes {
  /// Pictures of the sky, or `None` for black.
  pub textures: [Option<String>; 2],
  /// Irradiance of each picture, which lights surfaces from every side, or `None` to light them by
  /// [`sky_irradiance`](crate::RenderLighting::sky_irradiance).
  pub irradiance: [Option<String>; 2],
  /// Multiplier of the pictures.
  pub color: Vec3,
  /// Scale of the pictures and their colour where the sky itself is shown; traced reflections of it take the colour
  /// alone.
  pub brightness: f32,
  /// Whether the sky is shown through the tonemap's curve. Linear lighting always shows it so.
  pub is_tonemapped: bool,
  /// Turn around the vertical in radians.
  pub rotation: f32,
}

impl Default for RenderSkyCubes {
  /// Returns a noon's levels without any picture.
  fn default() -> Self {
    Self {
      textures: [None, None],
      irradiance: [None, None],
      color: Vec3::splat(0.851001),
      brightness: 0.66,
      is_tonemapped: false,
      rotation: 0.0,
    }
  }
}
