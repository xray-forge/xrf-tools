use std::fmt;

/// Reason a level change is refused, leaving the game on the level it plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLevelError {
  /// The level entered has no game graph level, so no vertex to arrive on.
  LevelOffGraph { level: String },
  /// The player stands on no game graph vertex to set out from.
  PlayerOffGraph,
  /// The game graph holds no vertex on the level entered.
  ArrivalNotFound { level: String },
}

impl fmt::Display for GameLevelError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::LevelOffGraph { level } => write!(formatter, "the game graph has no level '{level}'"),
      Self::PlayerOffGraph => write!(formatter, "the player stands on no game graph level to set out from"),
      Self::ArrivalNotFound { level } => {
        write!(formatter, "the game graph holds no vertex on '{level}' to arrive on")
      }
    }
  }
}
