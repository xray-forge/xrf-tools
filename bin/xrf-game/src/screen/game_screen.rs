use xrf_game_objects::ObjectId;

use crate::state::game_frame::GameFrame;

/// A player's screen taking clicks over the game, one at a time, as X-Ray's actor menu shows one mode at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameScreen {
  /// The player's own inventory, opened by its `inventory` key.
  Inventory,
  /// A box or a body searched beside the player's inventory, opened by the use key on it (X-Ray's dead body
  /// search mode).
  Search { holder: ObjectId },
}

impl GameScreen {
  /// Returns whether the screen may stay open over `frame`: the inventory always, a search screen only while the frame
  /// offers its holder, which it stops doing out of reach (X-Ray's `CUIActorMenu::CheckDistance`) or once the search
  /// rule refuses it.
  pub(crate) fn is_open_over(self, frame: &GameFrame) -> bool {
    match self {
      Self::Inventory => true,
      Self::Search { holder } => frame.find_searchable(holder).is_some(),
    }
  }
}
