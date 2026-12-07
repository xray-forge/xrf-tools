use std::fmt;
use std::io::ErrorKind;

use xrf_error::XrfError;

/// Tool failure, attributed once: the bridge refused before asking the game, the game failed the request, a check the
/// game ran did not pass, or the game was lost. Agents read the first words to tell which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameFailure {
  /// Bridge refusal: an argument, a bound, no driven game, no log, or a stale file.
  Bridge(String),
  /// Game's own failure message.
  Game(String),
  /// Check the game ran that did not pass, as a replay parting from its recording; a full sentence saying how.
  Check(String),
  /// Game unreachable or silent: gone, timed out, or a failed stream; a full sentence naming the game.
  Lost(String),
}

impl GameFailure {
  /// Prefix of bridge refusals.
  pub const BRIDGE: &'static str = "The bridge refused: ";

  /// Prefix of game refusals.
  pub const GAME: &'static str = "The game refused: ";

  /// Creates a bridge refusal for `reason`.
  pub fn refused(reason: impl Into<String>) -> Self {
    Self::Bridge(reason.into())
  }

  /// Converts `error` from talking to the game or reading its files: stream errors mean a lost game, anything else a
  /// bridge refusal, with the message only.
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
      | XrfError::Internal { message } => Self::Bridge(message),
      other => Self::Bridge(other.to_string()),
    }
  }
}

impl fmt::Display for GameFailure {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Bridge(reason) => write!(formatter, "{}{reason}", Self::BRIDGE),
      Self::Game(reason) => write!(formatter, "{}{reason}", Self::GAME),
      Self::Check(sentence) | Self::Lost(sentence) => formatter.write_str(sentence),
    }
  }
}
