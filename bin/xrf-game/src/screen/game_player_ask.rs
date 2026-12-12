use xrf_game_ui::{UiInventoryAction, UiSearchAction};

/// A click in one of the player's screens, which the game turns into commands after the build that took it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GamePlayerAsk {
  Inventory(UiInventoryAction),
  Search(UiSearchAction),
}

impl GamePlayerAsk {
  /// Returns whether it asks its screen closed, by the window's close button.
  pub(crate) fn is_close(self) -> bool {
    matches!(
      self,
      Self::Inventory(UiInventoryAction::Close) | Self::Search(UiSearchAction::Close)
    )
  }
}
