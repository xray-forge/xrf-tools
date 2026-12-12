use xrf_game_devtools::{DevtoolsOverlay, DevtoolsOverlayRoom};
use xrf_game_ui::{UiHud, UiHudView, UiInventory, UiInventoryAction, UiInventoryView};

/// The player's screens lent to the developer layer for one build: the HUD under the open screen, and what the screen
/// was clicked for, which the game takes after the build.
#[derive(Debug, Default)]
pub(crate) struct GamePlayerOverlay {
  pub hud: Option<UiHud>,
  pub inventory: Option<UiInventory>,
  pub asked: Vec<UiInventoryAction>,
}

impl DevtoolsOverlay for GamePlayerOverlay {
  fn show(&mut self, ui: &egui::Ui, room: DevtoolsOverlayRoom) {
    if let Some(hud) = &self.hud {
      UiHudView::show(ui, hud, room.camera);
    }

    if let Some(inventory) = &self.inventory {
      self.asked.extend(UiInventoryView::show(ui, inventory));
    }
  }
}
