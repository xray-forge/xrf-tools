use xrf_game_overlay::OverlayCorners;
use xrf_game_ui::{UiHud, UiHudView, UiInventory, UiInventoryView, UiSearch, UiSearchView};

use crate::screen::game_player_ask::GamePlayerAsk;

/// The player's screens lent to one overlay build: the HUD under the open screen, the inventory or search window open,
/// and what the window was clicked for, which the game takes after the build.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerOverlay {
  pub hud: Option<UiHud>,
  pub inventory: Option<UiInventory>,
  pub search: Option<UiSearch>,
  pub asked: Vec<GamePlayerAsk>,
}

impl GamePlayerOverlay {
  /// Paints the screens over `ui`, the HUD's readout above the bottom right corner the host keeps, adding what the
  /// window was clicked for in each of a build's passes.
  pub(crate) fn show(&mut self, ui: &egui::Ui, corners: OverlayCorners) {
    if let Some(hud) = &self.hud {
      UiHudView::show(ui, hud, corners.bottom_right);
    }

    if let Some(inventory) = &self.inventory {
      self.asked.extend(
        UiInventoryView::show(ui, inventory)
          .into_iter()
          .map(GamePlayerAsk::Inventory),
      );
    }

    if let Some(search) = &self.search {
      self
        .asked
        .extend(UiSearchView::show(ui, search).into_iter().map(GamePlayerAsk::Search));
    }
  }
}
