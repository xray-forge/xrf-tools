use xrf_renderer_contract::StaticObjectHemisphere;

use crate::host::object::world_object_key::WorldObjectKey;

/// Lighting of an object at its requested position: the level's estimate there, or the source's fallback without a
/// level estimator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjectEstimate {
  /// The number of the request it answers, to tell an answer for an object since placed again under its key.
  pub request: u32,
  pub key: WorldObjectKey,
  /// `None` leaves the model's own vertex lighting.
  pub hemisphere: Option<StaticObjectHemisphere>,
}
