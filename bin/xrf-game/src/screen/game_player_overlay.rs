use xrf_game_developer::{DeveloperOverlay, DeveloperOverlayRoom};
use xrf_game_ui::{UiHud, UiHudView, UiInventory, UiInventoryAction, UiInventoryView};

/// The player's screens lent to the developer layer for one build: the HUD under the open screen, and what the screen
/// was clicked for, which the game takes after the build.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerOverlay {
  pub hud: Option<UiHud>,
  pub inventory: Option<UiInventory>,
  pub asked: Vec<UiInventoryAction>,
}

impl DeveloperOverlay for GamePlayerOverlay {
  fn show(&mut self, ui: &egui::Ui, room: DeveloperOverlayRoom) {
    if let Some(hud) = &self.hud {
      UiHudView::show(ui, hud, room.camera);
    }

    if let Some(inventory) = &self.inventory {
      self.asked.extend(UiInventoryView::show(ui, inventory));
    }
  }
}
