use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// The simulation's load stage, named by a loading view and timed in the log. Each load lists its stages: only the
/// run's first mounts the tree. A run that shows the game adds the stages of its own after these.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GameLoadStage {
  /// Tree mounted and engine detected.
  Tree,
  /// Spawn read and the actor's level found.
  Spawn,
  /// Spawn objects, simulation and player configs.
  Game,
  /// Level read for the world.
  Level,
  /// Level collision built for physics.
  Physics,
}

impl GameLoadStage {
  /// Lists a load's stages in start order, the tree's when it is mounted for the load (`is_mounting`).
  pub fn list(is_mounting: bool) -> Vec<Self> {
    [Self::Tree, Self::Spawn, Self::Game, Self::Level, Self::Physics]
      .into_iter()
      .filter(|stage| is_mounting || *stage != Self::Tree)
      .collect()
  }

  /// Lists a level change's stages in start order: the level for the world and its collision when the game enters it
  /// (`is_entering`, not when a replay entered it already).
  pub(crate) fn list_travel(is_entering: bool) -> Vec<Self> {
    [Self::Level, Self::Physics]
      .into_iter()
      .filter(|stage| is_entering || *stage != Self::Physics)
      .collect()
  }

  /// Returns the loading view title.
  pub fn get_title(self) -> &'static str {
    match self {
      Self::Tree => "Mounting the game",
      Self::Spawn => "Reading the spawn",
      Self::Game => "Starting a new game",
      Self::Level => "Reading the level",
      Self::Physics => "Building the level's collision",
    }
  }
}

impl From<GameSessionReadStage> for GameLoadStage {
  /// The load stage the simulation's read stage `stage` shows as.
  fn from(stage: GameSessionReadStage) -> Self {
    match stage {
      GameSessionReadStage::Start => Self::Game,
      GameSessionReadStage::Level => Self::Level,
      GameSessionReadStage::Physics => Self::Physics,
    }
  }
}
