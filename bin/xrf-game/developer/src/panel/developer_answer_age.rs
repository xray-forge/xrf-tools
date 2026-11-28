use std::time::Duration;

/// How fresh what a panel shows of the running game is: no answer yet, the last answer's age, or none to come as the
/// game's loop stopped before answering.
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
  /// The line a panel shows it as.
  pub fn describe(self) -> String {
    match self {
      Self::Waiting => String::from("Waiting for the game's first answer"),
      Self::Answered { age } => format!("Answered {:.1} s ago", age.as_secs_f32()),
      Self::Lost => String::from("No answer: the game's loop stopped"),
    }
  }
}
