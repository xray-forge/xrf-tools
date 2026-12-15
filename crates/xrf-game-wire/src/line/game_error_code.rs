use serde::{Deserialize, Serialize};

/// Kind of a failed answer a bridge tells apart from the game's other refusals, beside its `error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameErrorCode {
  /// The line carried an id but no request this game reads: a kind it does not know, or a known kind with fields it
  /// cannot read, as a bridge and a game built apart send and take.
  UnreadableRequest,
}
