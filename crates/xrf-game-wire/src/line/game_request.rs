use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::line::game_request_kind::GameRequestKind;
use crate::line::game_response::GameResponse;

/// Request line from bridge to game: an id the answer echoes and the request, as
/// `{"id":"3","kind":"command","name":"camera pose","values":{"position":[1,2,3],"free":true}}`. Ids are unique per
/// connection, so bridges never take each other's answers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameRequest {
  /// Id the answer echoes.
  pub id: String,
  /// Request, its arguments beside its `kind`.
  #[serde(flatten)]
  pub kind: GameRequestKind,
}

impl GameRequest {
  /// Bridge wait for a non-wait answer, above the longest input and the capture frame wait. The game drops requests
  /// still held shortly after it.
  pub const ANSWER_WAIT: Duration = Duration::from_secs(30);

  /// Parses a request line; `None` for other lines (`read` says what the game answers them).
  pub fn parse(line: &str) -> Option<Self> {
    Self::read(line).ok()
  }

  /// Reads a request line, else the answer refusing it where it is a JSON object with a string `id`
  /// ([`GameResponse::fail_unreadable`]): naming its `kind` where it has one, saying it is not one this game takes and
  /// why serde read none. A line with no id to answer is `Err(None)`, which the reader skips.
  ///
  /// # Errors
  ///
  /// Returns the refusal, or `None` where the line carries no id.
  pub fn read(line: &str) -> Result<Self, Option<GameResponse>> {
    let line: &str = line.trim();

    serde_json::from_str::<Self>(line).map_err(|_| {
      let read: Value = serde_json::from_str(line).ok()?;
      let id: &str = read.get("id")?.as_str()?;
      // Read again from the value, so the reason names what is wrong without a column of a line nobody sees.
      let error: String = Self::deserialize(&read).err()?.to_string();
      let reason: String = match read.get("kind").and_then(Value::as_str) {
        Some(kind) => format!("a '{kind}' request is not one this game takes: {error}"),
        None => format!("the request is not one this game takes: {error}"),
      };

      Some(GameResponse::fail_unreadable(id, reason))
    })
  }
}
