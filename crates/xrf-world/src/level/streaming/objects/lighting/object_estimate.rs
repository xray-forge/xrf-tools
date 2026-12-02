use xrf_math::glam::Mat4;
use xrf_visual::HemiEstimate;

use crate::host::object::world_object_key::WorldObjectKey;

/// Level lighting of an object at its requested position; `None` without a level estimator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjectEstimate {
  pub key: WorldObjectKey,
  /// Transform when requested, to detect answers for a position it has left.
  pub transform: Mat4,
  /// Estimate in engine space.
  pub estimate: Option<HemiEstimate>,
}
