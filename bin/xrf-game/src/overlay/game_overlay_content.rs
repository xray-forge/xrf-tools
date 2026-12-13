use xrf_game_devtools::{DevtoolsBuild, DevtoolsReadouts};
use xrf_game_overlay::{OverlayContent, OverlayCorners};
use xrf_game_ui::{UiMainMenu, UiMainMenuView, UiSaves, UiSavesView};

use crate::screen::game_player_overlay::GamePlayerOverlay;

/// What the game lends one overlay build, each crate's views in the host's stages: the main menu's dim under all, the
/// tools' strips and readouts, the player's screens, the panels, then the main menu itself, or its saves window in
/// place of its buttons.
pub(crate) struct GameOverlayContent<'a> {
  pub devtools: DevtoolsBuild<'a>,
  pub main_menu: Option<&'a mut UiMainMenu>,
  pub saves: Option<&'a mut UiSaves>,
  pub player: Option<&'a mut GamePlayerOverlay>,
}

impl OverlayContent for GameOverlayContent<'_> {
  fn show_back(&mut self, ui: &mut egui::Ui) {
    if let Some(main_menu) = self.main_menu.as_deref() {
      UiMainMenuView::dim(ui, main_menu);
    }
  }

  fn show_top(&mut self, ui: &mut egui::Ui) {
    self.devtools.show_top(ui);
  }

  fn show_corners(&mut self, ui: &mut egui::Ui, free: egui::Rect) -> OverlayCorners {
    let DevtoolsReadouts { frame, camera } = self.devtools.show_readouts(ui, free);

    OverlayCorners {
      top_left: frame,
      bottom_right: camera,
    }
  }

  fn show_screens(&mut self, ui: &mut egui::Ui, corners: OverlayCorners) {
    if let Some(player) = self.player.as_deref_mut() {
      player.show(ui, corners);
    }
  }

  fn show_panels(&mut self, ui: &mut egui::Ui, room: egui::Rect) {
    self.devtools.show_panels(ui, room);
  }

  fn show_front(&mut self, ui: &mut egui::Ui) {
    if let Some(saves) = self.saves.as_deref_mut() {
      UiSavesView::show(ui, saves);
    } else if let Some(main_menu) = self.main_menu.as_deref_mut() {
      UiMainMenuView::show(ui, main_menu);
    }
  }
}
