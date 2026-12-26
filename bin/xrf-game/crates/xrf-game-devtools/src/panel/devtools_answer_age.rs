use std::time::Duration;

/// Age of a panel's data: no answer yet, the last answer's age, or no more answers because the loop stopped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DevtoolsAnswerAge {
  #[default]
  Waiting,
  Answered {
    age: Duration,
  },
  Lost,
}

impl DevtoolsAnswerAge {
  /// Returns the line a panel shows.
  pub fn describe(self) -> String {
    match self {
      Self::Waiting => String::from("Waiting for the game's first answer"),
      Self::Answered { age } => format!("Answered {:.1} s ago", age.as_secs_f32()),
      Self::Lost => String::from("No answer: the game's loop stopped"),
    }
  }
}
