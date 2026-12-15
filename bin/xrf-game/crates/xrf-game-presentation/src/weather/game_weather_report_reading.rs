use serde::Serialize;
use xrf_environment::WeatherDescriptor;
use xrf_world::WorldWeatherReport;

use crate::weather::game_ambient_reading::GameAmbientReading;
use crate::weather::game_weather_effect_reading::GameWeatherEffectReading;

/// A view's weather as agents read it, every time named with its unit, as [`WorldWeatherReport`] keeps it. The mix in
/// `current` keeps the keyframe's own names, the ones a keyframe set by hand takes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameWeatherReportReading<'a> {
  /// The view weather's time of day, in game seconds since midnight.
  pub(crate) time_of_day_s: f32,
  /// The times of the two keyframes blended between, in seconds since midnight, the effect's own while one plays.
  pub(crate) between_s: [f32; 2],
  /// How far from the first to the second, a ratio.
  pub(crate) weight: f32,
  /// The effect playing, or null.
  pub(crate) effect: Option<GameWeatherEffectReading<'a>>,
  /// How many of the level's modifiers reach the camera.
  pub(crate) modifiers: u32,
  /// What is mixed now as one keyframe, without the modifiers.
  pub(crate) current: &'a WeatherDescriptor,
  /// The ambient effects near the camera, null until the level's particles are read.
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
