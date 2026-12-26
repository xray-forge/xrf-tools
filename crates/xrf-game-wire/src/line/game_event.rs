use serde::{Deserialize, Serialize};

use crate::description::game_description_digest::GameDescriptionDigest;

/// Line the game sends without a request, named by its `event`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum GameEvent {
  /// The game accepts requests. A game started at launch is running with its whole level drawn; otherwise the first
  /// frame is drawn on the menu.
  Ready {
    /// Name of the shown level; `None` while no game runs.
    level: Option<String>,
    /// Digest of the description the game answers `describe` with. A bridge requests the description only when this
    /// differs from the digest of the one it lists.
    description_digest: GameDescriptionDigest,
    /// Whether this is a development run, which has the entries its description marks `development`.
    #[serde(rename = "development")]
    is_development: bool,
  },
}
