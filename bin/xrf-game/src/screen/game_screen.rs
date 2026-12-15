use xrf_game_inventory::HolderSearch;
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameEvent, GameFrame};

/// A player's screen taking clicks over the game, one at a time, as X-Ray's actor menu shows one mode at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameScreen {
  /// The player's own inventory, opened by its `inventory` key.
  Inventory,
  /// A box or a body searched beside the player's inventory, opened as the loop tells the player's use key met it
  /// (X-Ray's dead body search mode).
  Search { holder: ObjectId },
}

impl GameScreen {
  /// Returns the screen `event` opens for `player`: the search window over the holder the player's use met; `None` for
  /// any other event, another creature's search among them.
  pub(crate) fn find_opened(event: &GameEvent, player: ObjectId) -> Option<Self> {
    match event {
      GameEvent::Search(HolderSearch { owner, holder }) if *owner == player => Some(Self::Search { holder: *holder }),
      _ => None,
    }
  }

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
