use serde_json::Value;
use xrf_game_console::Pending;

/// How the control endpoint answers a read: at once, as JSON or why not, for a read of what presentation holds or one
/// it refuses; or later, once the loop read what it asked between two of its ticks.
#[derive(Debug)]
pub(crate) enum GameReadReply {
  /// Answered at once: the JSON, or why not.
  Now(Result<Value, String>),
  /// Answered once the loop replies: the JSON, or why not.
  Later(Pending<Result<Value, String>>),
}
