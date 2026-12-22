use xrf_math::glam::Vec3;

use crate::goal::move_status::MoveStatus;

/// What following a path for a tick asks of the creature and changes in the path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PathStep {
  /// Engine-space velocity along the ground in metres a second.
  pub(crate) velocity: Vec3,
  /// Turns it has passed, from the first.
  pub(crate) passed: usize,
  pub(crate) status: MoveStatus,
}
