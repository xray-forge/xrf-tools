use std::fmt;

use crate::time::game_time_refusal::GameTimeRefusal;

/// Reason the game state refuses a command, by refusing system, in that system's words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameRefusal {
  Time(GameTimeRefusal),
}

impl fmt::Display for GameRefusal {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Time(refusal) => refusal.fmt(formatter),
    }
  }
}
