use crate::bridge::log::game_log_tail::GameLogTail;

/// Result of one pass over a log.
pub(crate) struct GameLogRead {
  /// Kept records.
  pub(crate) tail: GameLogTail,
  /// Offset after the last line read, the next mark's position.
  pub(crate) end: u64,
  /// Whether the pass started at the top or at the mark, so the count of omitted records is complete.
  pub(crate) is_whole: bool,
}
