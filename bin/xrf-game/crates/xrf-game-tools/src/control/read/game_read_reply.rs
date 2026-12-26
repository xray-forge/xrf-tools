use serde::Serialize;
use serde_json::Value;
use xrf_game_console::Pending;

/// Reply of a read: immediate for presentation reads and refusals, later for loop reads.
#[derive(Debug)]
pub(crate) enum GameReadReply {
  /// Immediate JSON or reason.
  Now(Result<Value, String>),
  /// JSON or reason once the loop replies.
  Later(Pending<Result<Value, String>>),
}

impl GameReadReply {
  /// Encodes `reading` as JSON.
  pub(crate) fn encode(reading: &impl Serialize) -> Result<Value, String> {
    serde_json::to_value(reading).map_err(|error| format!("the read did not write as JSON: {error}"))
  }
}
