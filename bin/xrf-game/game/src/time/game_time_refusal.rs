use std::fmt;

/// Reason game time refuses a change: a time factor that is not a number above zero, which would stop or reverse the
/// day (`GameTime::advance` rounds a negative step to zero).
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
