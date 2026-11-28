use xrf_math::glam::Mat4;
use xrf_visual::HemiEstimate;

use crate::host::object::world_object_key::WorldObjectKey;

/// How the level lights one object where it stood when asked; none where the level has no estimator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjectEstimate {
  pub key: WorldObjectKey,
  /// Where it stood when asked, so an answer for a place it has left since is told apart.
  pub transform: Mat4,
  /// In engine space, as the estimator answers it.
  pub estimate: Option<HemiEstimate>,
}
