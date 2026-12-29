use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// Stage of a load, shown by the loading view and timed in the log. Only a load that builds the run's host mounts the
/// tree. A run that shows the game adds its own stages after these.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GameLoadStage {
  /// Tree mounted and engine detected.
  Tree,
  /// Levels' graphs read and joined into the world's.
  World,
  /// Placed objects, simulation and player configs.
  Game,
  /// Level read for the world.
  Level,
  /// Level collision built for physics.
  Physics,
}

impl GameLoadStage {
  /// Lists the stages of a load in start order, with the tree's when `is_mounting`.
  pub fn list(is_mounting: bool) -> Vec<Self> {
    [Self::Tree, Self::World, Self::Game, Self::Level, Self::Physics]
      .into_iter()
      .filter(|stage| is_mounting || *stage != Self::Tree)
      .collect()
  }

  /// Returns the title shown in the loading view.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Tree => "Mounting the game",
      Self::World => "Reading the world",
      Self::Game => "Starting a new game",
      Self::Level => "Reading the level",
      Self::Physics => "Building the level's collision",
    }
  }
}

impl From<GameSessionReadStage> for GameLoadStage {
  /// Returns the load stage that shows the session's read `stage`.
  fn from(stage: GameSessionReadStage) -> Self {
    match stage {
      GameSessionReadStage::Start => Self::Game,
      GameSessionReadStage::Level => Self::Level,
      GameSessionReadStage::Physics => Self::Physics,
    }
  }
}
