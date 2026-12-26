use xrf_math::glam::Vec3;

/// Rain of a weather keyframe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderRainfall {
  /// Colour of the drops (`rain_color`).
  pub color: Vec3,
  /// Density of the rain (`rain_density`), in `(0, 1]`.
  pub density: f32,
}
