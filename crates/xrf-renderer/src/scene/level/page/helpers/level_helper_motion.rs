use xrf_math::glam::{Mat4, Vec3};

use crate::host::level::helpers::render_helper_shape::RenderHelperShape;

/// Helped object moved by an object motion: its index, motion, axes, local shapes and current position.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelHelperMotion {
  /// Index among the scene's helped objects.
  pub object: usize,
  pub motion: String,
  /// Transform without translation, applied under the motion's position.
  pub axes: Mat4,
  pub shapes: Vec<RenderHelperShape>,
  /// Renderer space.
  pub place: Vec3,
}
