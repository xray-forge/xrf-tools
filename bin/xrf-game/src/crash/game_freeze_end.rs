use serde::{Deserialize, Serialize};

/// End of a freeze.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameFreezeEnd {
  /// The game went on, after standing still for `seconds` in all.
  Recovered { seconds: u32 },
  /// The game ended well before it was seen to go on, as one does that its player closed meanwhile.
  Ended,
  /// The game stopped on a crash, which has a report of its own.
  Crashed,
  /// The process ended without a word: it was ended from outside, or by the limit of its own shutdown.
  Unexplained,
}
