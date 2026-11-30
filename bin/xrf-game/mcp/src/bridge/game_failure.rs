use std::fmt;
use std::io::ErrorKind;

use xrf_error::XrfError;

/// Why a tool did not do what it was asked, said once by who failed: the bridge turning the call away before any game
/// was asked, the game answering the request as failed, or the game lost on the way. An agent reads the first words to
/// know which, and no further prefix follows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameFailure {
  /// The bridge turned the call away itself: an argument, a bound, no game driven, no log, a file left over.
  Bridge(String),
  /// The game answered the request as failed, in its own words.
  Game(String),
  /// The game could not be asked or did not answer: gone, quiet past its time, or its stream failed; a whole sentence
  /// naming the game.
  Lost(String),
}

impl GameFailure {
  /// What a refusal of the bridge's starts with.
  pub const BRIDGE: &'static str = "The bridge refused: ";

  /// What a refusal of the game's starts with.
  pub const GAME: &'static str = "The game refused: ";

  /// The bridge refusing for `reason`.
  pub fn refused(reason: impl Into<String>) -> Self {
    Self::Bridge(reason.into())
  }

  /// What the bridge says of `error`, met talking to the game or reading its files: a lost game for the game's streams,
  /// the bridge's refusal for anything else, its own words without the error's kind.
  pub fn of_error(error: XrfError) -> Self {
    match error {
      XrfError::Io {
        kind: ErrorKind::TimedOut,
        message,
      } => Self::Lost(format!("The game did not answer in time: {message}")),
      XrfError::Io {
        kind: ErrorKind::BrokenPipe | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted,
        message,
      } => Self::Lost(format!("The game is gone: {message}")),
      XrfError::Io { message, .. }
      | XrfError::NotFound { message }
      | XrfError::Invalid { message }
      | XrfError::Unexpected { message } => Self::Bridge(message),
      other => Self::Bridge(other.to_string()),
    }
  }
}

impl fmt::Display for GameFailure {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Bridge(reason) => write!(formatter, "{}{reason}", Self::BRIDGE),
      Self::Game(reason) => write!(formatter, "{}{reason}", Self::GAME),
      Self::Lost(sentence) => formatter.write_str(sentence),
    }
  }
}
