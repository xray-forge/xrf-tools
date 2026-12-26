use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::line::game_request_kind::GameRequestKind;
use crate::line::game_response::GameResponse;

/// Request line from the bridge to the game: an id that the answer repeats, and the request, as
/// `{"id":"3","kind":"command","name":"camera pose","values":{"position":[1,2,3],"free":true}}`. Ids are unique per
/// connection, so a bridge never takes another's answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameRequest {
  /// Id that the answer repeats.
  pub id: String,
  /// Request, whose arguments are fields beside its `kind`.
  #[serde(flatten)]
  pub kind: GameRequestKind,
}

impl GameRequest {
  /// Time the bridge waits for any answer except a wait's, longer than the longest input and the wait for a capture's
  /// frame. The game drops requests it still holds shortly after it.
  pub const ANSWER_WAIT: Duration = Duration::from_secs(30);

  /// Parses a request line; `None` for any other line. [`Self::read`] also gives the game's answer to such a line.
  pub fn parse(line: &str) -> Option<Self> {
    Self::read(line).ok()
  }

  /// Reads a request line.
  ///
  /// # Errors
  ///
  /// Returns the answer that refuses the line ([`GameResponse::fail_unreadable`]) when it is a JSON object with a
  /// string `id`, or `None` when it has no id to answer and is skipped.
  pub fn read(line: &str) -> Result<Self, Option<GameResponse>> {
    let line: &str = line.trim();

    serde_json::from_str::<Self>(line).map_err(|_| {
      let read: Value = serde_json::from_str(line).ok()?;
      let id: &str = read.get("id")?.as_str()?;
      // Parsed again from the value, so the reason has no line and column numbers.
      let error: String = Self::deserialize(&read).err()?.to_string();
      let reason: String = match read.get("kind").and_then(Value::as_str) {
        Some(kind) => format!("a '{kind}' request is not one this game takes: {error}"),
        None => format!("the request is not one this game takes: {error}"),
      };

      Some(GameResponse::fail_unreadable(id, reason))
    })
  }
}
