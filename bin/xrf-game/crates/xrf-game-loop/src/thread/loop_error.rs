use std::fmt;

/// Reason no tick takes a sent command.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopError {
  /// A replay is running, until tick `end`.
  Replaying { end: u64 },
  /// A load replaced the state the command was sent to before a tick took it.
  Restored,
  /// The thread stopped.
  Stopped,
}

impl fmt::Display for LoopError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Replaying { end } => write!(
        formatter,
        "the game replays a recorded session to tick {end} and lets live commands go until then"
      ),
      Self::Restored => write!(formatter, "a save was loaded before the game took it"),
      Self::Stopped => write!(formatter, "the game loop stopped"),
    }
  }
}
