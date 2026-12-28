use xrf_math::glam::Vec3;

use crate::goal::move_status::MoveStatus;

/// Result of following a path for a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PathStep {
  /// Engine-space offset along the ground to the next point; zero to stand.
  pub(crate) way: Vec3,
  /// Highest speed in m/s at which the creature slows down in time and does not pass the point.
  pub(crate) speed_limit: f32,
  /// Number of turns passed, from the first.
  pub(crate) passed: usize,
  /// Ground under the ledge the creature has come to, the turn after those passed, which it takes once it steps down.
  pub(crate) landing: Option<Vec3>,
  pub(crate) status: MoveStatus,
}
