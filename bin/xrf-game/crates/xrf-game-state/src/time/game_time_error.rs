use std::fmt;

/// Refusal of a time factor that is not finite and above zero, which would stop or reverse the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameTimeError {
  Factor { factor: f32 },
}

impl fmt::Display for GameTimeError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Factor { factor } => write!(
        formatter,
        "a time factor of {factor} is no number of game seconds a second above 0"
      ),
    }
  }
}
