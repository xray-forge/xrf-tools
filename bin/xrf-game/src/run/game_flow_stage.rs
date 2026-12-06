use xrf_game_wire::GameWaitFlow;

/// Main thread flow stage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameFlowStage {
  /// No game runs and none loads: the menu shows.
  Menu,
  /// Load running: its view covers the window and the player is held while the game opens beneath.
  Loading,
  /// A game is played.
  Playing,
}

impl GameFlowStage {
  /// Returns the name the status read and the bridge's `flow` wait give it.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Menu => "menu",
      Self::Loading => "loading",
      Self::Playing => "playing",
    }
  }
}

impl From<GameWaitFlow> for GameFlowStage {
  fn from(flow: GameWaitFlow) -> Self {
    match flow {
      GameWaitFlow::Menu => Self::Menu,
      GameWaitFlow::Loading => Self::Loading,
      GameWaitFlow::Playing => Self::Playing,
    }
  }
}
