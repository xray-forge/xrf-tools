use std::fmt;

use serde::{Deserialize, Serialize};

use crate::crash::game_freeze::GameFreeze;

/// Reason for a run's report: its end, or a freeze it may go on after. It formats as sentences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCrashCause {
  /// Error the run returned.
  Error(String),
  /// Freeze.
  Frozen(GameFreeze),
  /// Native crash, by the system's name for it.
  Native(String),
  /// Rust panic.
  Panic,
  /// End the run told nothing of, after a panic it had survived so far.
  Unexplained,
}

impl fmt::Display for GameCrashCause {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Error(error) => write!(formatter, "The game stopped: {error}"),
      Self::Frozen(freeze) => freeze.fmt(formatter),
      Self::Native(cause) => write!(formatter, "The game stopped on a native crash: {cause}."),
      Self::Panic => write!(formatter, "The game stopped on a panic."),
      Self::Unexplained => write!(formatter, "The game panicked and then ended without telling why."),
    }
  }
}
