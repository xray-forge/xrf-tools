use xrf_game_state::GameSessionReadStage;

/// Level load stage, named by the loading view and timed in the log. Each load lists its stages: only the run's first
/// mounts the tree, and only one before the renderer first drew waits for it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum GameLoadStage {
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
  /// Renderer device, passes and DLSS started, until it draws.
  Renderer,
  /// Level sectors and textures uploaded until all settle.
  Streaming,
}

impl GameLoadStage {
  /// Lists a load's stages in start order: the tree's when it is mounted for the load, the renderer's when it has not
  /// drawn yet.
  pub(crate) fn list(is_mounting: bool, is_renderer_starting: bool) -> Vec<Self> {
    [
      (Self::Tree, is_mounting),
      (Self::Spawn, true),
      (Self::Game, true),
      (Self::Level, true),
      (Self::Physics, true),
      (Self::Renderer, is_renderer_starting),
      (Self::Streaming, true),
    ]
    .into_iter()
    .filter_map(|(stage, is_listed)| is_listed.then_some(stage))
    .collect()
  }

  /// Lists a level change's stages in start order: the level for the world, its collision when the game enters it
  /// (`is_entering`, not when a replay entered it already), and streaming.
  pub(crate) fn list_travel(is_entering: bool) -> Vec<Self> {
    [Self::Level, Self::Physics, Self::Streaming]
      .into_iter()
      .filter(|stage| is_entering || *stage != Self::Physics)
      .collect()
  }

  /// Returns the loading view title.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Tree => "Mounting the game",
      Self::Spawn => "Reading the spawn",
      Self::Game => "Starting a new game",
      Self::Level => "Reading the level",
      Self::Physics => "Building the level's collision",
      Self::Renderer => "Starting the renderer",
      Self::Streaming => "Streaming the level",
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
