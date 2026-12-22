use std::sync::Arc;

use xrf_math::glam::Vec3;

/// A way a fallen body may get up.
#[derive(Clone, Debug, PartialEq)]
pub struct GetUp {
  /// The motion it plays; `None` to straighten up into its stand.
  pub motion: Option<Arc<str>>,
  /// Where the creature stands for the motion's start to cover the body, beside the ground's height.
  pub position: Vec3,
  /// The heading it so faces, in radians.
  pub yaw: f32,
  pub seconds: f32,
}
