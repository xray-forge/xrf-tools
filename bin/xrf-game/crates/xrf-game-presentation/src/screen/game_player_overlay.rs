use xrf_game_overlay::OverlayCorners;
use xrf_game_ui::{UiHud, UiHudView};

use crate::screen::game_player_request::GamePlayerRequest;
use crate::screen::game_player_window::GamePlayerWindow;

/// Player's screens of one overlay build: the HUD under the open window, and the window's requests.
#[derive(Debug, Default)]
pub struct GamePlayerOverlay {
  pub hud: Option<UiHud>,
  pub window: Option<GamePlayerWindow>,
  pub asked: Vec<GamePlayerRequest>,
}

impl GamePlayerOverlay {
  /// Paints the screens over `ui`, with the HUD's readout above the host's bottom right corner.
  ///
  /// It collects the window's requests in each pass of the build.
  pub(crate) fn show(&mut self, ui: &egui::Ui, corners: OverlayCorners) {
    if let Some(hud) = &self.hud {
      UiHudView::show(ui, hud, corners.bottom_right);
    }

    if let Some(window) = &self.window {
      self.asked.extend(window.show(ui));
    }
  }
}
