use xrf_game_overlay::OverlayCorners;
use xrf_game_ui::{UiHud, UiHudView, UiInventory, UiInventoryAction, UiInventoryView};

/// The player's screens lent to one overlay build: the HUD under the open screen, and what the screen was clicked for,
/// which the game takes after the build.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerOverlay {
  pub hud: Option<UiHud>,
  pub inventory: Option<UiInventory>,
  pub asked: Vec<UiInventoryAction>,
}

impl GamePlayerOverlay {
  /// Paints the screens over `ui`, the HUD's readout above the bottom right corner the host keeps, adding what the
  /// window was clicked for in each of a build's passes.
  pub(crate) fn show(&mut self, ui: &egui::Ui, corners: OverlayCorners) {
    if let Some(hud) = &self.hud {
      UiHudView::show(ui, hud, corners.bottom_right);
    }

    if let Some(inventory) = &self.inventory {
      self.asked.extend(UiInventoryView::show(ui, inventory));
    }
  }
}
