use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldAmbientEffectReport;

/// Playing ambient effect of the weather for agents, from [`WorldAmbientEffectReport`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAmbientEffectReading<'a> {
  /// Section in `effects.ltx`.
  pub(crate) name: &'a str,
  /// Effect or group of `particles.xr` it plays.
  pub(crate) particles: &'a str,
  /// Real milliseconds of its life left, zero while its last particles die out.
  #[serde(with = "xrf_units::duration_ms")]
  pub(crate) remaining_ms: Duration,
}

impl<'a> GameAmbientEffectReading<'a> {
  /// Creates the reading of `effect`.
  pub(crate) fn of(effect: &'a WorldAmbientEffectReport) -> Self {
    Self {
      name: &effect.name,
      particles: &effect.particles,
      remaining_ms: effect.remaining,
    }
  }
}
