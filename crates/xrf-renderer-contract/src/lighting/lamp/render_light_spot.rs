use std::sync::Arc;

use xrf_math::glam::Vec3;

/// Cone of a spot light.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLightSpot {
  pub direction: Vec3,
  /// Direction to the right of the cone, which turns the projector; zero to stand it upright in the world.
  pub right: Vec3,
  /// Angle from the direction to the edge of the cone, in radians.
  pub outer_angle: f32,
  /// Texture the light is cast through.
  pub projector: Option<Arc<str>>,
}

impl RenderLightSpot {
  /// Returns the angle across the whole cone, in radians.
  pub fn get_cone_angle(&self) -> f32 {
    self.outer_angle * 2.0
  }
}
