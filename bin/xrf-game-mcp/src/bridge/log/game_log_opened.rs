use crate::bridge::log::game_log_file::GameLogFile;

/// Opened log with the words for the answer's first line that say which log it is.
pub(crate) struct GameLogOpened {
  /// Open log.
  pub(crate) file: GameLogFile,
  /// Description of the log, such as the driven game's or the newest.
  pub(crate) source: String,
}
