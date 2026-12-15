use xrf_game_devtools::{DevtoolsBuild, DevtoolsReadouts};
use xrf_game_overlay::{OverlayContent, OverlayCorners};

/// What the tools lend one build of the game's overlay, in the host's stages: the menu bar and the drawer across the
/// top, the readouts in the corners and the panels in the room between.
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
