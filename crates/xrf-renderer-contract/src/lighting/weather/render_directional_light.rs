use xrf_math::glam::Vec3;

/// Directional light beside the sun that casts no shadow, such as a studio's fill or rim light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderDirectionalLight {
  /// Direction the light travels, in renderer space, of unit length.
  pub direction: Vec3,
  /// Colour as authored, like a lamp's.
  pub color: Vec3,
}
