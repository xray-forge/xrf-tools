use serde::Serialize;
use serde_json::Value;
use xrf_game_console::Pending;

/// Read answer: immediate for presentation reads and refusals, or later once the loop reads between ticks.
#[derive(Debug)]
pub(crate) enum GameReadReply {
  /// Immediate JSON or reason.
  Now(Result<Value, String>),
  /// JSON or reason once the loop replies.
  Later(Pending<Result<Value, String>>),
}

impl GameReadReply {
  /// Encodes `reading` as the JSON a read answers.
  pub(crate) fn encode(reading: &impl Serialize) -> Result<Value, String> {
    serde_json::to_value(reading).map_err(|error| format!("the read did not write as JSON: {error}"))
  }
}
