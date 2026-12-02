use serde::{Deserialize, Serialize};

/// Unrequested game line, named by its `event`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum GameEvent {
  /// Level shown and requests accepted.
  Ready {
    /// Level shown.
    level: String,
  },
}
