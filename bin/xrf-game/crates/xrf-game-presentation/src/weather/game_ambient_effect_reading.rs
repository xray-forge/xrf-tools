use std::time::Duration;

use serde::Serialize;
use xrf_world::WorldAmbientEffectReport;

/// The weather's ambient effect playing near a view's camera as agents read it, its life left named with its unit, as
/// [`WorldAmbientEffectReport`] keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAmbientEffectReading<'a> {
  /// Its `effects.ltx` section.
  pub(crate) name: &'a str,
  /// The `particles.xr` effect or group it plays.
  pub(crate) particles: &'a str,
  /// Real milliseconds its life has left, zero while what it emitted dies out.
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
