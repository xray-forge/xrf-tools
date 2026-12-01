use std::fmt;

use crate::time::game_time_refusal::GameTimeRefusal;

/// Why the game's state refuses a command, by the system that refuses it, said as that system says it.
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
