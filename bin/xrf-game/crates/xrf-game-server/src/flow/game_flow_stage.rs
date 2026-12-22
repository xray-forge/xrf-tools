/// Stage the game's flow stands at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameFlowStage {
  /// No game runs and none loads: a run showing the game shows its menu.
  Menu,
  /// A load holds the game: it opens, changes levels or takes a save, or a run showing it has not yet released its view
  /// of the load.
  Loading,
  /// A game is played, on through a seamless level change too.
  Playing,
}

impl GameFlowStage {
  /// Returns the name the status read and the bridge's `flow` wait give it.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Menu => "menu",
      Self::Loading => "loading",
      Self::Playing => "playing",
    }
  }
}
