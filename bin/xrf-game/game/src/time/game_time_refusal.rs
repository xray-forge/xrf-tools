use std::fmt;

/// Why the game's time refuses a change: a time factor that is no number above zero, at which the day would stand still
/// or run back (`GameTime::advance` rounds a step's game time below zero to none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameTimeRefusal {
  Factor { factor: f32 },
}

impl fmt::Display for GameTimeRefusal {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Factor { factor } => write!(
        formatter,
        "a time factor of {factor} is no number of game seconds a second above 0"
      ),
    }
  }
}
