use xrf_game_objects::ObjectId;
use xrf_game_ui::{UiInventory, UiInventoryView, UiSearch, UiSearchView};

use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_player_request::GamePlayerRequest;
use crate::screen::game_search_window::GameSearchWindow;

/// Window of the player's open screen, filled for one overlay build.
#[derive(Debug)]
pub enum GamePlayerWindow {
  /// Player's own inventory.
  Inventory(UiInventory),
  /// Search of `holder` beside the player's inventory.
  Search { holder: ObjectId, search: UiSearch },
}

impl GamePlayerWindow {
  /// Paints the window over `ui`, returning the requests of its clicks in this pass, in order.
  pub(crate) fn show(&self, ui: &egui::Ui) -> Vec<GamePlayerRequest> {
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
