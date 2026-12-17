use std::sync::Arc;

use xrf_game_inventory::HolderSearch;
use xrf_game_loop::{GameLoop, LoopModel, LoopSubscription};
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameInventoryModel, GameSearchModel, GameSearchModelRead, GameState};

use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_player_frame::GamePlayerFrame;
use crate::screen::game_player_window::GamePlayerWindow;
use crate::screen::game_search_window::GameSearchWindow;

/// A player's screen open over the game with what it needs while it is, one at a time, as X-Ray's actor menu shows one
/// mode at a time.
#[derive(Debug)]
pub(crate) enum GameScreen {
  /// The player's own inventory.
  Inventory,
  /// A box or a body searched beside the player's inventory (X-Ray's dead body search mode), its model subscribed to
  /// while it is searched.
  Search {
    holder: ObjectId,
    model: LoopSubscription<Option<GameSearchModel>>,
  },
}

impl GameScreen {
  /// Creates the screen of `search`, subscribing to its holder in `game_loop`.
  pub(crate) fn search(search: HolderSearch, game_loop: &GameLoop<GameState>) -> Self {
    let HolderSearch { owner, holder } = search;

    Self::Search {
      holder,
      model: game_loop.subscribe(GameSearchModelRead { owner, holder }),
    }
  }

  /// Returns whether the screen can no longer stay open: a search once its read refuses the holder, out of reach
  /// (X-Ray's `CUIActorMenu::CheckDistance`) or by the search rule; one whose subscription the loop has yet to take
  /// stays.
  pub(crate) fn is_gone(&self) -> bool {
    match self {
      Self::Inventory => false,
      Self::Search { model, .. } => model.get_latest().is_some_and(|latest| latest.model.is_none()),
    }
  }

  /// Creates the screen's window beside what the player `carried`, items pictured as `frame` lends them; `None` while
  /// a search has no model of its holder.
  pub(crate) fn create_window(
    &self,
    carried: &GameInventoryModel,
    frame: GamePlayerFrame<'_>,
  ) -> Option<GamePlayerWindow> {
    match self {
      Self::Inventory => Some(GamePlayerWindow::Inventory(GameInventoryWindow::create(
        carried,
        frame.catalog,
        frame.icons,
      ))),
      Self::Search { holder, model } => {
        let latest: Arc<LoopModel<Option<GameSearchModel>>> = model.get_latest()?;

        Some(GamePlayerWindow::Search {
          holder: *holder,
          search: GameSearchWindow::create(latest.model.as_ref()?, carried),
        })
      }
    }
  }
}
