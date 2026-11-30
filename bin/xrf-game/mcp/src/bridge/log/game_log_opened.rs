use crate::bridge::log::game_log_file::GameLogFile;

/// The log a read opened, and which it is, as the answer's first line says it: the driven game's, the one a mark
/// names, or the newest while no game is driven.
pub(crate) struct GameLogOpened {
  /// The log, opened.
  pub(crate) file: GameLogFile,
  /// Which log it is, in words.
  pub(crate) source: String,
}
