use serde::{Deserialize, Serialize};

/// Unrequested game line, named by its `event`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum GameEvent {
  /// Requests accepted: the game started at launch stands ready, or the first frame is drawn with none started.
  Ready {
    /// Level shown; `None` while no game runs.
    level: Option<String>,
  },
}
