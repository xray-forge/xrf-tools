use xrf_renderer::{RenderViewOptions, RenderViewOutput};

use crate::game_settings::GameSettings;

impl GameSettings {
  /// Returns the view options from these features and upscaling, with renderer defaults for the rest.
  pub fn get_view_options(&self) -> RenderViewOptions {
    RenderViewOptions {
      features: self.view.clone(),
      output: RenderViewOutput {
        upscaling: self.upscaling,
        ..RenderViewOutput::default()
      },
      ..RenderViewOptions::default()
    }
  }

  /// Clamps renderer and world settings to their bounds, so they read as played, plus sensitivity and volumes. Window
  /// settings are unchanged.
  pub fn hold_to_bounds(&mut self) {
    let mut options: RenderViewOptions = self.get_view_options();

    options.hold_to_bounds();
    self.render.hold_to_bounds();
    self.view = options.features;
    self.upscaling = options.output.upscaling;
    self.world.hold_to_bounds();
    self.input.hold_to_bounds();
    self.audio.hold_to_bounds();
  }
}
