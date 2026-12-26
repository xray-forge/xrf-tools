use std::sync::Arc;

use xrf_math::glam::Vec3;

/// Way for a fallen body to get up.
#[derive(Clone, Debug, PartialEq)]
pub struct GetUp {
  /// Motion to play; `None` to straighten up into the stand.
  pub motion: Option<Arc<str>>,
  /// Place of the creature at which the motion's start covers the body, its height aside.
  pub position: Vec3,
  /// Yaw of the creature there, in radians.
  pub yaw: f32,
  pub seconds: f32,
}
