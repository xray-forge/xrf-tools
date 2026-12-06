use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Game answer to one request, a standard output line with the request id: a result or the game's own error, which the
/// bridge reports as refused by the game.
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
}

impl GameResponse {
  /// Creates a successful answer to `id` with `result`.
  pub fn succeed(id: &str, result: Value) -> Self {
    Self {
      id: id.to_owned(),
      ok: true,
      result: Some(result),
      error: None,
    }
  }

  /// Creates a failed answer to `id` with `error`.
  pub fn fail(id: &str, error: impl Into<String>) -> Self {
    Self {
      id: id.to_owned(),
      ok: false,
      result: None,
      error: Some(error.into()),
    }
  }
}
