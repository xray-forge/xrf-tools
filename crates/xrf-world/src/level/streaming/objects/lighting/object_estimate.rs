use xrf_math::glam::Mat4;
use xrf_renderer_contract::StaticObjectHemisphere;

use crate::host::object::world_object_key::WorldObjectKey;

/// Lighting of an object at its requested position: the level's estimate there, or the source's fallback without a
/// level estimator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjectEstimate {
  pub key: WorldObjectKey,
  /// Transform when requested, to detect answers for a position it has left.
  pub transform: Mat4,
  /// `None` leaves the model's own vertex lighting.
  pub hemisphere: Option<StaticObjectHemisphere>,
}
