use xrf_logging::LogRecord;

use crate::bridge::log::game_log_tail::GameLogTail;

/// What a game that is gone left at its log's end: its first panics whole, and its last error records.
pub(crate) struct GameLogEnd {
  /// The first panics, whole.
  pub(crate) panics: Vec<LogRecord>,
  /// The last error records that are no panic.
  pub(crate) errors: GameLogTail,
}
