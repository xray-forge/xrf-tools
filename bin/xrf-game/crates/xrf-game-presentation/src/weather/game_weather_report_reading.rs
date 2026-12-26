use serde::Serialize;
use xrf_environment::WeatherDescriptor;
use xrf_world::WorldWeatherReport;

use crate::weather::game_ambient_reading::GameAmbientReading;
use crate::weather::game_weather_effect_reading::GameWeatherEffectReading;

/// View's weather for agents, from [`WorldWeatherReport`].
///
/// The mix in `current` uses the keyframe's own field names, which a keyframe set by hand takes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameWeatherReportReading<'a> {
  /// Time of day in game seconds since midnight.
  pub(crate) time_of_day_s: f32,
  /// Times of the two blended keyframes in seconds since midnight, those of the effect while one plays.
  pub(crate) between_s: [f32; 2],
  /// Blend factor from the first keyframe to the second, from 0 to 1.
  pub(crate) weight: f32,
  /// Playing effect, or null.
  pub(crate) effect: Option<GameWeatherEffectReading<'a>>,
  /// Number of the level's modifiers that reach the camera.
  pub(crate) modifiers: u32,
  /// Current mix as one keyframe, without the modifiers.
  pub(crate) current: &'a WeatherDescriptor,
  /// Ambient effects near the camera, null until the level's particles are read.
  pub(crate) ambient: Option<GameAmbientReading<'a>>,
}

impl<'a> GameWeatherReportReading<'a> {
  /// Creates the reading of `report`.
  pub fn of(report: &'a WorldWeatherReport) -> Self {
    Self {
      time_of_day_s: report.time,
      between_s: report.between,
      weight: report.weight,
      effect: report.effect.as_ref().map(GameWeatherEffectReading::of),
      modifiers: report.modifiers,
      current: &report.current,
      ambient: report.ambient.as_ref().map(GameAmbientReading::of),
    }
  }
}
