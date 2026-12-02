/// Main thread flow stage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameFlowStage {
  /// No game runs and none loads.
  Menu,
  /// Load running: its view covers the window and the player is held while the game opens beneath.
  Loading,
  /// A game is played.
  Playing,
}
