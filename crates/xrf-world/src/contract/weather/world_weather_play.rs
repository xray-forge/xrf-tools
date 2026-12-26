use serde::{Deserialize, Serialize};
use xrf_environment::WeatherDescriptor;

/// Weather choice of a level viewport.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WorldWeatherPlay {
  /// No weather: the level is lit by a fixed noon of `default_clear`.
  None,
  /// Named cycle of the level's game, read through the level's source.
  Cycle { name: String },
  /// Keyframe set by hand, played as a cycle of one; the sun uses its angles on either engine.
  Keyframe { keyframe: Box<WeatherDescriptor> },
}
