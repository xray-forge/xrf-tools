use serde::Serialize;

/// One of Atmosfear's weather states on the extended engine: a state of `[weather_cycles]` in
/// `dynamic_weather_graphs.ltx`, and the cycles `[cycle_<state>]` lists for it, one of which the script plays.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AtmosfearCycle {
  /// The state's name, such as `clear` or `storm`.
  pub state: String,
  /// Cycles under `environment\weathers`, in the order listed.
  pub presets: Vec<String>,
}
