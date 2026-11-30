use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::wire::game_request_kind::GameRequestKind;

/// One request line the bridge writes to the game: an id its answer echoes, and what it asks, as
/// `{"id":"3","kind":"pose","position":[1,2,3],"target":[1,2,4]}`. A bridge makes its ids unique to its connection,
/// so no answer to another bridge's request is taken for one of its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameRequest {
  /// What the answer echoes.
  pub id: String,
  /// What the request asks, its arguments beside its `kind`.
  #[serde(flatten)]
  pub kind: GameRequestKind,
}

impl GameRequest {
  /// How long the bridge waits for the answer to a request other than a wait, which adds its own timeout: past the
  /// longest input a request may play and the capture's wait for a frame. The game drops a request it still holds a
  /// little after this, as nobody waits for its answer any more.
  pub const ANSWER_WAIT: Duration = Duration::from_secs(30);

  /// The request one line holds, none for a line that is not one: the reader skips it.
  pub fn parse(line: &str) -> Option<Self> {
    serde_json::from_str(line.trim()).ok()
  }
}
