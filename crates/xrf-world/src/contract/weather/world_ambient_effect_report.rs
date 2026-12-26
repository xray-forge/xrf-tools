use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Ambient effect of the weather playing near a viewport's camera.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldAmbientEffectReport {
  /// Section in `effects.ltx`.
  pub name: String,
  /// Effect or group in `particles.xr`.
  pub particles: String,
  /// Real time left; zero while the remaining particles die out.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub remaining: Duration,
}
