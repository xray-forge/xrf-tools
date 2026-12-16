use xrf_math::glam::Vec3;

/// A light as far away as the sun that lights a scene beside it, casting no shadow: a studio's fill or rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderDirectionalLight {
  /// The direction its light travels, in renderer space, of length one.
  pub direction: Vec3,
  /// Its colour as authored, as a lamp's is.
  pub color: Vec3,
}
