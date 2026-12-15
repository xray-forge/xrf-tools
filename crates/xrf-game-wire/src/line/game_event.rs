use serde::{Deserialize, Serialize};

use crate::description::game_description_digest::GameDescriptionDigest;

/// Unrequested game line, named by its `event`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum GameEvent {
  /// Requests accepted: the game started at launch stands ready, or the first frame is drawn with none started.
  Ready {
    /// Level shown; `None` while no game runs.
    level: Option<String>,
    /// The digest of the description the game answers `describe` with, so a bridge asks for it only where the one it
    /// lists differs; `None` from a game older than its description, which a bridge reads alike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description_digest: Option<GameDescriptionDigest>,
  },
}
