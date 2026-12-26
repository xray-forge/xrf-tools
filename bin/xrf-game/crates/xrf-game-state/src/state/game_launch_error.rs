use std::fmt;

/// Reason a launch is refused. A refused launch changes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLaunchError {
  /// Object without a mover, so not an online creature.
  NoMover { creature: u64 },
  /// Section without a stagger definition, such as the player's.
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
