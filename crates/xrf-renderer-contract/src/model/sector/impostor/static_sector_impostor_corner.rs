use xrf_math::glam::{Vec2, Vec3};

/// Corner of an impostor's facet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StaticSectorImpostorCorner {
  pub position: Vec3,
  /// Coordinate in its surface's textures.
  pub uv: Vec2,
  /// Share of the sky's light that reaches it, from 0 to 1.
  pub sky_visibility: f32,
  /// Share of the sun's light that reaches it, from 0 to 1.
  pub sun: f32,
}
