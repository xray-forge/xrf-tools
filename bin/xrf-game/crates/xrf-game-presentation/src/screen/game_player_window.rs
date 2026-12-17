use xrf_game_objects::ObjectId;
use xrf_game_ui::{UiInventory, UiInventoryView, UiSearch, UiSearchView};

use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_player_ask::GamePlayerAsk;
use crate::screen::game_search_window::GameSearchWindow;

/// The window of the player's open screen, filled for one overlay build.
#[derive(Debug)]
pub enum GamePlayerWindow {
  /// The player's own inventory.
  Inventory(UiInventory),
  /// `holder` searched beside the player's inventory.
  Search { holder: ObjectId, search: UiSearch },
}

impl GamePlayerWindow {
  /// Paints the window over `ui`, returning what its clicks in this pass ask, in the order made.
  pub(crate) fn show(&self, ui: &egui::Ui) -> Vec<GamePlayerAsk> {
    match self {
      Self::Inventory(inventory) => UiInventoryView::show(ui, inventory)
        .into_iter()
        .map(GameInventoryWindow::read)
        .collect(),
      Self::Search { holder, search } => UiSearchView::show(ui, search)
        .into_iter()
        .map(|action| GameSearchWindow::read(action, *holder))
        .collect(),
    }
  }
}
