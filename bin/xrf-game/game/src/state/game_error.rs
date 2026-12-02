use std::fmt;

use crate::time::game_time_error::GameTimeError;

/// Reason the game state refuses a command, by refusing system, in that system's words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameError {
  Time(GameTimeError),
}

impl fmt::Display for GameError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Time(refusal) => refusal.fmt(formatter),
    }
  }
}
