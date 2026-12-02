use crate::bridge::log::game_log_file::GameLogFile;

/// Opened log and its description for the answer's first line: the driven game's, the one a mark names, or the newest
/// when none is driven.
pub(crate) struct GameLogOpened {
  /// Open log.
  pub(crate) file: GameLogFile,
  /// Which log it is, in words.
  pub(crate) source: String,
}
