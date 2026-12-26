use std::fmt;
use std::io::ErrorKind;

use xrf_error::XrfError;
use xrf_game_wire::{GameErrorCode, GameResponse};

/// Tool failure whose first words say who failed: the bridge, the game, its start, a check, or a lost game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameFailure {
  /// Bridge refusal: an argument, a bound, no driven game, no log, or a stale file.
  Bridge(String),
  /// Game's own failure message.
  Game(String),
  /// Game's refusal of its command line, as written on its standard error.
  Start(String),
  /// Failed check, such as a replay parting from its recording, as a full sentence.
  Check(String),
  /// Game gone, timed out or with a failed stream, as a full sentence naming the game.
  Lost(String),
}

impl GameFailure {
  /// Prefix of bridge refusals.
  pub const BRIDGE: &'static str = "The bridge refused: ";

  /// Prefix of game refusals.
  pub const GAME: &'static str = "The game refused: ";

  /// Prefix of a game's refusal of its start.
  pub const START: &'static str = "The game refused its start: ";

  /// Advice added when the game could not read a request.
  pub const PROTOCOL_SKEW: &'static str =
    "This bridge and this game disagree on the protocol; reconnecting the bridge or rebuilding may help";

  /// Creates a bridge refusal for `reason`.
  pub fn refused(reason: impl Into<String>) -> Self {
    Self::Bridge(reason.into())
  }

  /// Creates the refusal in the game's failed `response`, adding [`Self::PROTOCOL_SKEW`] to an unreadable request.
  pub fn of_refusal(response: GameResponse) -> Self {
    let error: String = response.error.unwrap_or_default();

    Self::Game(match response.code {
      Some(GameErrorCode::UnreadableRequest) => format!("{error}. {}", Self::PROTOCOL_SKEW),
      None => error,
    })
  }

  /// Creates the refusal of a start from the game's standard error, `errors`; an empty one says nothing was written.
  pub fn refused_start(errors: Option<String>) -> Self {
    Self::Start(
      errors
        .filter(|errors| !errors.is_empty())
        .unwrap_or_else(|| String::from("it said nothing on standard error")),
    )
  }

  /// Converts an error from talking to the game or reading its files.
  ///
  /// A stream error or timeout means a lost game; any other error is a bridge refusal with only the message.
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
