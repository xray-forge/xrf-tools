use serde::{Deserialize, Serialize};

/// Kind of a failed answer that a bridge handles apart from the game's other refusals, sent beside the `error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameErrorCode {
  /// The line has an id but is not a request this game can read: its kind is unknown, or its fields are invalid for the
  /// kind. This happens when the bridge and the game come from different builds.
  UnreadableRequest,
}
