use xrf_math::glam::Vec3;

use crate::goal::move_status::MoveStatus;

/// What following a path for a tick asks of the creature and changes in the path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PathStep {
  /// Engine-space way along the ground to the next point; zero to stand.
  pub(crate) way: Vec3,
  /// Most speed in metres a second at which it slows down in time for what lies ahead and does not pass the point.
  pub(crate) speed_limit: f32,
  /// Turns it has passed, from the first.
  pub(crate) passed: usize,
  pub(crate) status: MoveStatus,
}
