use serde::Serialize;
use xrf_world::WorldWeatherEffectReport;

/// Playing weather effect for agents, from [`WorldWeatherEffectReport`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameWeatherEffectReading<'a> {
  /// Name of the effect.
  pub(crate) name: &'a str,
  /// Game seconds until the cycle continues.
  pub(crate) remaining_s: f32,
}

impl<'a> GameWeatherEffectReading<'a> {
  /// Creates the reading of `effect`.
  pub(crate) fn of(effect: &'a WorldWeatherEffectReport) -> Self {
    Self {
      name: &effect.name,
      remaining_s: effect.remaining,
    }
  }
}
