use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::line::game_error_code::GameErrorCode;

/// Game's answer to one request, a line of its standard output with the request's id: a result, or an error in the
/// game's own words. A `code` marks a refusal that the bridge handles apart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameResponse {
  /// Id of the request.
  pub id: String,
  /// Whether the request succeeded.
  pub ok: bool,
  /// Result of a request that succeeded.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub result: Option<Value>,
  /// Reason a request failed.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub error: Option<String>,
  /// Kind of a failure that the bridge handles apart; `None` when the game refused a request it could read. It is left
  /// out of the line when `None`.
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

  /// Creates the answer to a line with the id `id` that the game cannot read as a request, for the reason `error`
  /// ([`GameErrorCode::UnreadableRequest`]).
  pub fn fail_unreadable(id: &str, error: impl Into<String>) -> Self {
    Self {
      code: Some(GameErrorCode::UnreadableRequest),
      ..Self::fail(id, error)
    }
  }
}
