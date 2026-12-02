use std::time::Duration;

/// Freshness of a panel's game data: no answer yet, the last answer's age, or none coming because the loop stopped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeveloperAnswerAge {
  #[default]
  Waiting,
  Answered {
    age: Duration,
  },
  Lost,
}

impl DeveloperAnswerAge {
  /// Returns the line a panel shows.
  pub fn describe(self) -> String {
    match self {
      Self::Waiting => String::from("Waiting for the game's first answer"),
      Self::Answered { age } => format!("Answered {:.1} s ago", age.as_secs_f32()),
      Self::Lost => String::from("No answer: the game's loop stopped"),
    }
  }
}
