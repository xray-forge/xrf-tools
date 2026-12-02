use std::fmt;

/// Reason the loop refuses a sent command: it is replaying a session whose end it has not reached, or its thread
/// stopped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoopRefusal {
  Replaying { end: u64 },
  Stopped,
}

impl fmt::Display for LoopRefusal {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Replaying { end } => write!(
        formatter,
        "the game replays a recorded session to tick {end} and lets live commands go until then"
      ),
      Self::Stopped => write!(formatter, "the game loop stopped"),
    }
  }
}
