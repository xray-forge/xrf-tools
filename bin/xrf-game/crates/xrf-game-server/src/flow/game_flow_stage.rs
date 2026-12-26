/// Stage of the game's flow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameFlowStage {
  /// No game runs or loads.
  Menu,
  /// A load holds the game: it opens, changes levels or restores a save, or the load's view is not released yet.
  Loading,
  /// A game is played, also during a seamless level change.
  Playing,
}

impl GameFlowStage {
  /// Returns the name used by the status read and the bridge's `flow` wait.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Menu => "menu",
      Self::Loading => "loading",
      Self::Playing => "playing",
    }
  }
}
