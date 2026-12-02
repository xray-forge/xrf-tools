/// Level load stage, named by the loading view and timed in the log. Loads declare their stages; only the first launch
/// starts the renderer.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum GameLoadStage {
  /// Tree mounted and engine detected.
  Tree,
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
  /// First launch stages in start order.
  pub(crate) const LAUNCH: [Self; 6] = [
    Self::Tree,
    Self::Game,
    Self::Level,
    Self::Physics,
    Self::Renderer,
    Self::Streaming,
  ];

  /// Returns the loading view title.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Tree => "Mounting the game",
      Self::Game => "Starting a new game",
      Self::Level => "Reading the level",
      Self::Physics => "Building the level's collision",
      Self::Renderer => "Starting the renderer",
      Self::Streaming => "Streaming the level",
    }
  }
}
