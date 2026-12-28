use std::fmt;

use serde::{Deserialize, Serialize};

/// Reason a run ended. It formats as one sentence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCrashCause {
  /// Error the run returned.
  Error(String),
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
      Self::Native(cause) => write!(formatter, "The game stopped on a native crash: {cause}."),
      Self::Panic => write!(formatter, "The game stopped on a panic."),
      Self::Unexplained => write!(formatter, "The game panicked and then ended without telling why."),
    }
  }
}
