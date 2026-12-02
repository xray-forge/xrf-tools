use xrf_logging::LogRecord;

use crate::bridge::log::game_log_tail::GameLogTail;

/// End of a departed game's log: its first panics whole and its last error records.
pub(crate) struct GameLogEnd {
  /// First panics, whole.
  pub(crate) panics: Vec<LogRecord>,
  /// Last non-panic error records.
  pub(crate) errors: GameLogTail,
}
