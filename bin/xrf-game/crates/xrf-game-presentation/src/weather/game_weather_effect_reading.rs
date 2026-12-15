use serde::Serialize;
use xrf_world::WorldWeatherEffectReport;

/// The weather effect a view plays as agents read it, its time left named with its unit, as
/// [`WorldWeatherEffectReport`] keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameWeatherEffectReading<'a> {
  /// The effect's name.
  pub(crate) name: &'a str,
  /// Game seconds until the cycle takes over again.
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
