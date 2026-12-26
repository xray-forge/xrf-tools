use serde::{Deserialize, Serialize};
use xrf_environment::WeatherDescriptor;

use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::contract::weather::world_weather_effect_report::WorldWeatherEffectReport;

/// State of a viewport's weather.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldWeatherReport {
  /// Time of day, in seconds since midnight.
  pub time: f32,
  /// Times of the two keyframes being blended, taken from the effect while one plays.
  pub between: [f32; 2],
  /// Blend weight from the first keyframe to the second.
  pub weight: f32,
  /// Effect playing now, if any.
  pub effect: Option<WorldWeatherEffectReport>,
  /// Number of the level's modifiers that reach the camera.
  pub modifiers: u32,
  /// Current mix as one keyframe, without the modifiers; the starting point for a keyframe set by hand.
  pub current: Box<WeatherDescriptor>,
  /// Ambient effects near the camera; `None` until the level's particles are read.
  pub ambient: Option<WorldAmbientReport>,
}
