use xrf_game_developer::{DeveloperOverlay, DeveloperOverlayRoom};
use xrf_game_ui::{UiHud, UiHudView};

/// The player's HUD lent to the developer layer, which hosts the one egui context: the seam between the layer's
/// overlay and the game UI's view, so neither crate depends on the other.
pub(crate) struct GameHudOverlay {
  pub(crate) hud: UiHud,
}

impl DeveloperOverlay for GameHudOverlay {
  /// Paints the HUD with its readout above the layer's camera readout.
  fn show(&self, ui: &egui::Ui, room: DeveloperOverlayRoom) {
    UiHudView::show(ui, &self.hud, room.camera);
  }
}
