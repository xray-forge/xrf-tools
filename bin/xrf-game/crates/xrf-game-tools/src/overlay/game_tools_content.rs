use xrf_game_devtools::{DevtoolsBuild, DevtoolsReadouts};
use xrf_game_overlay::{OverlayContent, OverlayCorners};

/// Tools' content of one overlay build: menu bar and drawer across the top, readouts in the corners, panels between.
pub(crate) struct GameToolsContent<'a> {
  pub(crate) devtools: DevtoolsBuild<'a>,
}

impl OverlayContent for GameToolsContent<'_> {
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

  fn show_panels(&mut self, ui: &mut egui::Ui, room: egui::Rect) {
    self.devtools.show_panels(ui, room);
  }
}
