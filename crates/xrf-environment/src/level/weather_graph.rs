use serde::Serialize;

use crate::level::weather_graph_state::WeatherGraphState;

/// A `dynamic_weather_graphs.ltx` graph. Each game hour `level_weathers.script` picks a state by weight and plays the
/// cycle `default_<state>`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherGraph {
  pub name: String,
  pub states: Vec<WeatherGraphState>,
}

impl WeatherGraph {
  /// Returns the cycle the script plays for a graph's state.
  pub fn cycle_of(state: &str) -> String {
    format!("default_{state}")
  }
}
