use std::fmt;

/// Reason a launch is refused, changing nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchError {
  /// Nothing moves the object: it is no online creature.
  NoMover { creature: u64 },
  /// Its section names no way to stagger, as the player's.
  NeverStaggers { creature: u64 },
}

impl fmt::Display for GameLaunchError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NoMover { creature } => write!(formatter, "object {creature} is no online creature to launch"),
      Self::NeverStaggers { creature } => write!(formatter, "object {creature} never staggers by its section"),
    }
  }
}
