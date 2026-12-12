use xrf_game_overlay::OverlayHold;

/// What the overlay did with one platform event, leaving the game what is the game's to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameOverlayTaken {
  /// Left to the game.
  Passed,
  /// Kept from the game, the overlay's alone: the drawer opened or shut, or input for egui.
  Kept,
  /// The tools key, asking tools mode switched; kept from the game.
  ToolsAsked,
  /// The pause key, asking the pause switched; kept from the game.
  PauseAsked,
  /// Escape asking a hold the game owns closed: tools mode, the player's screen or the main menu; kept from the game.
  CloseAsked(OverlayHold),
}
