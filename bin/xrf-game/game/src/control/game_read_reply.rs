use serde_json::Value;

use crate::control::game_read_pending::GameReadPending;

/// How the control endpoint answers a read: at once, as JSON or why not, for a read of what presentation holds or one
/// it refuses; or later, once the loop read what it asked at its next tick.
#[derive(Debug)]
pub(crate) enum GameReadReply {
  /// Answered at once: the JSON, or why not.
  Now(Result<Value, String>),
  /// Answered once the loop replies.
  Later(GameReadPending),
}
