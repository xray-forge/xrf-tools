use crate::bridge::log::game_log_tail::GameLogTail;

/// Result of one log pass: kept records, the offset after the last line read, and whether the pass covered everything
/// from the top or mark, so omitted counts are complete.
pub(crate) struct GameLogRead {
  /// Kept records.
  pub(crate) tail: GameLogTail,
  /// Offset after the last line read, the next mark's position.
  pub(crate) end: u64,
  /// Whether nothing before the pass's start was left unread.
  pub(crate) is_whole: bool,
}
