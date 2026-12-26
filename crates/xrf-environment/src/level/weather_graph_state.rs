use serde::Serialize;

/// One state of a weather graph, with the weight the script picks it by each hour.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherGraphState {
  /// The state's name, such as `clear` or `rain`, for which the script plays `default_<state>`.
  pub state: String,
  /// Weight relative to the graph's other states.
  pub weight: f32,
}
