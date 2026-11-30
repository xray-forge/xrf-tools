use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The game's answer to one request, a line on its standard output with the request's id: what it found, or why it
/// could not, in the game's words alone, which the bridge says the game refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameResponse {
  /// The request's id.
  pub id: String,
  /// Whether the request was done.
  pub ok: bool,
  /// What it found, where it was done.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub result: Option<Value>,
  /// Why it was not done.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub error: Option<String>,
}

impl GameResponse {
  /// The answer to the request `id`: done, finding `result`.
  pub fn succeed(id: &str, result: Value) -> Self {
    Self {
      id: id.to_owned(),
      ok: true,
      result: Some(result),
      error: None,
    }
  }

  /// The answer to the request `id`: not done, for `error`.
  pub fn fail(id: &str, error: impl Into<String>) -> Self {
    Self {
      id: id.to_owned(),
      ok: false,
      result: None,
      error: Some(error.into()),
    }
  }
}
