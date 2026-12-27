use serde::Serialize;

/// State of a state machine as tools show it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateReading {
  pub name: String,
  pub is_final: bool,
  /// Whether the state machine is in it.
  pub is_current: bool,
  /// Actions run as it is entered, as written.
  pub enter: Vec<String>,
}
