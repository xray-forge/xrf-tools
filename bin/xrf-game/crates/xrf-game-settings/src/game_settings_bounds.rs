use xrf_renderer_contract::{RenderFrameRate, RenderSettings, RenderViewOptions, RenderViewOutput};

use crate::game_settings::GameSettings;

impl GameSettings {
  /// Returns the renderer settings the game draws with: these, the frame rate limited to `MAX_FRAME_RATE` at most with
  /// or without vsync, a lower limit of the player's kept beneath it.
  pub fn get_render_settings(&self) -> RenderSettings {
    let limit: u32 = self
      .render
      .frame_rate
      .limit
      .filter(|limit| *limit > 0)
      .map_or(Self::MAX_FRAME_RATE, |limit| limit.min(Self::MAX_FRAME_RATE));

    RenderSettings {
      frame_rate: RenderFrameRate {
        limit: Some(limit),
        ..self.render.frame_rate
      },
      ..self.render
    }
  }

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
