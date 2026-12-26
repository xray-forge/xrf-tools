use serde::Serialize;

/// One cycle a level can play, with the graph and state that pick it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeatherOption {
  /// The cycle, under `environment\weathers`.
  pub cycle: String,
  /// The graph that plays it, or `atmosfear`; `None` for a cycle the level names itself.
  pub graph: Option<String>,
  /// The state of the graph or of Atmosfear that plays it, such as `clear` or `rain`.
  pub state: Option<String>,
}
