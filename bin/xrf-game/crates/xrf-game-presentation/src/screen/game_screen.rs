use std::sync::Arc;

use xrf_game_inventory::HolderSearch;
use xrf_game_loop::{GameLoop, LoopModel, LoopSubscription};
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameInventoryModel, GameSearchModel, GameSearchModelRead, GameState};

use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_player_frame::GamePlayerFrame;
use crate::screen::game_player_window::GamePlayerWindow;
use crate::screen::game_search_window::GameSearchWindow;

/// Player's screen open over the game with its subscriptions. Only one is open at a time, as in X-Ray's actor menu.
#[derive(Debug)]
pub(crate) enum GameScreen {
  /// Player's own inventory.
  Inventory,
  /// Search of a box, a body or a bag beside the player's inventory, X-Ray's dead body search mode.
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

  /// Returns whether the screen must close: a search whose holder is out of reach (X-Ray's
  /// `CUIActorMenu::CheckDistance`) or refused by the search rule.
  ///
  /// A search the loop has not subscribed yet stays open.
  pub(crate) fn is_gone(&self) -> bool {
    match self {
      Self::Inventory => false,
      Self::Search { model, .. } => model.get_latest().is_some_and(|latest| latest.model.is_none()),
    }
  }

  /// Creates the screen's window beside what the player `carried`, or `None` while a search has no model of its holder.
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
