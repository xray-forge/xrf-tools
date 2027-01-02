use xrf_math::glam::Vec3;

/// Rain of a weather keyframe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderRainfall {
  /// Colour of the drops.
  pub color: Vec3,
  /// Density of the rain, in `(0, 1]`.
  pub density: f32,
}
