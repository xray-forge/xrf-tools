use serde::{Deserialize, Serialize};

/// The list the engine keeps a cycle in.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WeatherCycleKind {
  /// Day under `environment\weathers`, played by `set_weather` (`load_weathers`).
  Cycle,
  /// Effect under `environment\weather_effects`, played over a cycle by `start_weather_fx` (`load_weather_effects`).
  /// The engine adds a keyframe of its own at midnight on either end.
  Effect,
}

impl WeatherCycleKind {
  /// Returns the name findings use for a keyframe of this kind.
  pub fn get_subject(self) -> &'static str {
    match self {
      Self::Cycle => "Weather",
      Self::Effect => "Weather effect",
    }
  }
}
