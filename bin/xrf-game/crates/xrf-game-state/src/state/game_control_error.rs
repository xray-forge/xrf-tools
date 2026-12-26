use std::fmt;

/// Reason a control command is refused. A refused command changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameControlError {
  /// No object has the id.
  NoObject { creature: u64 },
  /// Creature without an intent, so no controller takes its input, heading, use key or firearm commands.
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
