use std::fmt;

/// Reason a control command is refused, changing nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameControlError {
  /// The id names no object.
  NoObject { creature: u64 },
  /// The creature has no intent, so no controller takes its input, heading, use key or firearm's commands.
  NoIntent { creature: u64 },
}

impl fmt::Display for GameControlError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoObject { creature } => write!(formatter, "no object has id {creature} to control"),
      Self::NoIntent { creature } => write!(formatter, "object {creature} has no controller to take it"),
    }
  }
}
