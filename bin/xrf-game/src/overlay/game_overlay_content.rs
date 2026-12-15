use xrf_game_overlay::{OverlayBuild, OverlayContent, OverlayCorners, OverlayFrame, OverlayHost};
use xrf_game_ui::{UiMainMenu, UiMainMenuView, UiSaves, UiSavesView};

use crate::screen::game_player_overlay::GamePlayerOverlay;

/// What the game lends one overlay build, in the host's stages: the main menu's dim under all, what the tools lend
/// across the top and in the corners, the player's screens, the tools' panels, then the main menu itself, or its saves
/// window in place of its buttons.
pub(crate) struct GameOverlayContent<'a> {
  /// What the tools lend the top, corner and panel stages (`GameOverlayTools::lend`); `None` without tools.
  pub tools: Option<Box<dyn OverlayContent + 'a>>,
  pub main_menu: Option<&'a mut UiMainMenu>,
  pub saves: Option<&'a mut UiSaves>,
  pub player: Option<&'a mut GamePlayerOverlay>,
}

impl GameOverlayContent<'_> {
  /// Builds one frame of `overlay` on `host` with this content lent. Tools mode hides the main menu and its saves
  /// window, so the level they cover can be looked at.
  pub(crate) fn build(mut self, host: &mut OverlayHost, overlay: OverlayBuild<'_>) -> OverlayFrame {
    if overlay.holds.is_tools {
      self.main_menu = None;
      self.saves = None;
    }

    host.build(overlay, &mut self)
  }
}

impl OverlayContent for GameOverlayContent<'_> {
  fn show_back(&mut self, ui: &mut egui::Ui) {
    if let Some(main_menu) = self.main_menu.as_deref() {
      UiMainMenuView::dim(ui, main_menu);
    }
  }

  fn show_top(&mut self, ui: &mut egui::Ui) {
    if let Some(tools) = self.tools.as_deref_mut() {
      tools.show_top(ui);
    }
  }

  fn show_corners(&mut self, ui: &mut egui::Ui, free: egui::Rect) -> OverlayCorners {
    self
      .tools
      .as_deref_mut()
      .map_or_else(OverlayCorners::default, |tools| tools.show_corners(ui, free))
  }

  fn show_screens(&mut self, ui: &mut egui::Ui, corners: OverlayCorners) {
    if let Some(player) = self.player.as_deref_mut() {
      player.show(ui, corners);
    }
  }

  fn show_panels(&mut self, ui: &mut egui::Ui, room: egui::Rect) {
    if let Some(tools) = self.tools.as_deref_mut() {
      tools.show_panels(ui, room);
    }
  }

  fn show_front(&mut self, ui: &mut egui::Ui) {
    if let Some(saves) = self.saves.as_deref_mut() {
      UiSavesView::show(ui, saves);
    } else if let Some(main_menu) = self.main_menu.as_deref_mut() {
      UiMainMenuView::show(ui, main_menu);
    }
  }
}
