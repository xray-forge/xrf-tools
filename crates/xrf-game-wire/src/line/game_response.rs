use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::line::game_error_code::GameErrorCode;

/// Game answer to one request, a standard output line with the request id: a result or the game's own error, which the
/// bridge reports as refused by the game, with a `code` where the bridge tells that refusal apart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameResponse {
  /// Request id.
  pub id: String,
  /// Whether the request succeeded.
  pub ok: bool,
  /// Result, on success.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub result: Option<Value>,
  /// Error, on failure.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub error: Option<String>,
  /// Kind of the failure, where a bridge tells it apart; none for the game's refusal of a request it read, and from a
  /// game older than the field, which a bridge reads alike.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub code: Option<GameErrorCode>,
}

impl GameResponse {
  /// Creates a successful answer to `id` with `result`.
  pub fn succeed(id: &str, result: Value) -> Self {
    Self {
      id: id.to_owned(),
      ok: true,
      result: Some(result),
      error: None,
      code: None,
    }
  }

  /// Creates a failed answer to `id` with `error`.
  pub fn fail(id: &str, error: impl Into<String>) -> Self {
    Self {
      id: id.to_owned(),
      ok: false,
      result: None,
      error: Some(error.into()),
      code: None,
    }
  }

  /// Creates the answer to a line with id `id` that is no request the game reads, saying why in `error`
  /// ([`GameErrorCode::UnreadableRequest`]).
  pub fn fail_unreadable(id: &str, error: impl Into<String>) -> Self {
    Self {
      code: Some(GameErrorCode::UnreadableRequest),
      ..Self::fail(id, error)
    }
  }
}
