use xrf_game_overlay::OverlayCorners;
use xrf_game_ui::{UiHud, UiHudView};

use crate::screen::game_player_ask::GamePlayerAsk;
use crate::screen::game_player_window::GamePlayerWindow;

/// The player's screens lent to one overlay build: the HUD under the open screen's window, and what the window was
/// clicked for, which the game takes after the build.
#[derive(Debug, Default)]
pub struct GamePlayerOverlay {
  pub hud: Option<UiHud>,
  pub window: Option<GamePlayerWindow>,
  pub asked: Vec<GamePlayerAsk>,
}

impl GamePlayerOverlay {
  /// Paints the screens over `ui`, the HUD's readout above the bottom right corner the host keeps, adding what the
  /// window was clicked for in each of a build's passes.
  pub(crate) fn show(&mut self, ui: &egui::Ui, corners: OverlayCorners) {
    if let Some(hud) = &self.hud {
      UiHudView::show(ui, hud, corners.bottom_right);
    }

    if let Some(window) = &self.window {
      self.asked.extend(window.show(ui));
    }
  }
}
