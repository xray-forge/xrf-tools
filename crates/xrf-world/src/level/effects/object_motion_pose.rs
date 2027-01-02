use xrf_math::glam::{Mat4, Vec3};

/// Pose of an object motion this frame, in engine space, which what it carries follows (`CCustomZone::OnMove`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ObjectMotionPose {
  pub transform: Mat4,
  /// Velocity since the last frame, in metres per second.
  pub velocity: Vec3,
}
