use std::fmt;

/// Reason a level change is refused. The game stays on its level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameLevelError {
  /// Entered level is not on the game graph.
  LevelOffGraph { level: String },
  /// Player is not on the game graph, so no vertex to depart from.
  PlayerOffGraph,
  /// Game graph without a vertex on the entered level.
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
