use xrf_renderer_contract::{RenderFrameRate, RenderSettings, RenderViewOptions, RenderViewOutput};
use xrf_setting_schema::SettingSchema;

use crate::game_settings::GameSettings;

impl GameSettings {
  /// Returns the renderer settings the game draws with: these, a frame rate with no limit (none or zero) limited to
  /// `RenderFrameRate::MOST` with or without vsync, so a light scene or the menu never spends the GPU on thousands of
  /// frames a second. A limit set is held beneath it by the settings' bounds.
  pub fn get_render_settings(&self) -> RenderSettings {
    let frame_rate: RenderFrameRate = self.render.frame_rate;
    let limit: u32 = frame_rate
      .limit
      .filter(|limit| *limit > 0)
      .unwrap_or(RenderFrameRate::MOST);

    RenderSettings {
      frame_rate: RenderFrameRate {
        limit: Some(limit),
        ..frame_rate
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

  /// Holds every group to the bounds its schema describes, so the settings read as played; the view and upscaling
  /// together, as the renderer holds its view options. The window's size is never held.
  pub fn hold_to_bounds(&mut self) {
    let mut options: RenderViewOptions = self.get_view_options();

    options.hold_to_bounds();
    self.render.hold_to_bounds();
    self.view = options.features;
    self.upscaling = options.output.upscaling;
    self.world.hold_to_bounds();
    self.window.hold_to_bounds();
    self.input.hold_to_bounds();
    self.audio.hold_to_bounds();
  }
}
