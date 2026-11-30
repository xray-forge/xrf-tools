use crate::bridge::log::game_log_tail::GameLogTail;

/// What one pass over a log kept: the records a query keeps, where the line after the last read starts, and whether
/// the pass started at the log's top or a mark, so a count of records left out is whole.
pub(crate) struct GameLogRead {
  /// The records kept.
  pub(crate) tail: GameLogTail,
  /// Where the line after the last read starts, the mark's place.
  pub(crate) end: u64,
  /// Whether nothing before the pass's start was left unread.
  pub(crate) is_whole: bool,
}
