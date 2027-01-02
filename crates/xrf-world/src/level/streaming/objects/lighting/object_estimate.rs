use xrf_renderer_contract::StaticObjectSkyVisibility;

use crate::host::object::world_object_key::WorldObjectKey;

/// Estimated lighting of an object at its requested position, or the source's fallback when the level has no estimator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjectEstimate {
  /// Number of the request, which tells apart objects placed again under the same key.
  pub request: u32,
  pub key: WorldObjectKey,
  /// `None` leaves the model's own vertex lighting.
  pub hemisphere: Option<StaticObjectSkyVisibility>,
}
