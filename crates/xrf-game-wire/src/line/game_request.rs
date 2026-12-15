use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::line::game_request_kind::GameRequestKind;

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

  /// Parses a request line; `None` for other lines, which the reader skips.
  pub fn parse(line: &str) -> Option<Self> {
    serde_json::from_str(line.trim()).ok()
  }
}
