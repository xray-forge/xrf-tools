use std::fmt;
use std::io::ErrorKind;

use xrf_error::XrfError;

/// Tool failure, attributed once: the bridge refused before asking the game, the game failed the request or refused
/// its start, a check the game ran did not pass, or the game was lost. Agents read the first words to tell which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameFailure {
  /// Bridge refusal: an argument, a bound, no driven game, no log, or a stale file.
  Bridge(String),
  /// Game's own failure message.
  Game(String),
  /// Game's refusal of the command line it was started with, as it said it on standard error before standing ready.
  Start(String),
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

  /// Prefix of a game's refusal of its start.
  pub const START: &'static str = "The game refused its start: ";

  /// Creates a bridge refusal for `reason`.
  pub fn refused(reason: impl Into<String>) -> Self {
    Self::Bridge(reason.into())
  }

  /// Creates the refusal of a start whose game said `errors` on standard error, if it said anything it ended.
  pub fn refused_start(errors: Option<String>) -> Self {
    Self::Start(
      errors
        .filter(|errors| !errors.is_empty())
        .unwrap_or_else(|| String::from("it said nothing on standard error")),
    )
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
      Self::Start(reason) => write!(formatter, "{}{reason}", Self::START),
      Self::Check(sentence) | Self::Lost(sentence) => formatter.write_str(sentence),
    }
  }
}
