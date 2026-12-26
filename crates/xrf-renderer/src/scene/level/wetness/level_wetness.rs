use xrf_renderer_contract::{RenderLighting, RenderRainSettings};

use crate::scene::level::level_time::LevelTime;
use crate::scene::level::wetness::puddle_fill::PuddleFill;
use crate::scene::level::wetness::rain_wetness::RainWetness;

/// Wetness of the level and fill of its puddles, advanced once a frame by the driving viewport's rain and shared by
/// every view.
#[derive(Clone, Copy, Default)]
pub(crate) struct LevelWetness {
  wetness: RainWetness,
  puddle_fill: PuddleFill,
}

impl LevelWetness {
  /// Advances both to the scene's real time `time` under the rain in `lighting`, at the pace in `settings`, whatever
  /// the weather clock's speed.
  pub(crate) fn advance(&mut self, lighting: &RenderLighting, settings: &RenderRainSettings, time: LevelTime) {
    let density: f32 = lighting.rain.map_or(0.0, |rain| rain.density);
    let build_up: f32 = if settings.is_puddled() {
      RainWetness::ENHANCED_BUILD_UP
    } else {
      RainWetness::ENGINE_BUILD_UP
    };

    self.wetness.advance(time, density, settings.pace, build_up);
    self.puddle_fill.advance(time, density, settings.pace);
  }

  /// Returns the wetness of the level, in `[0, 1]`.
  pub(crate) fn get_wetness(&self) -> &RainWetness {
    &self.wetness
  }

  /// Returns the puddles' fill, the storminess of the rain and the soak of the level.
  pub(crate) fn get_puddles(&self) -> (f32, f32, f32) {
    self.puddle_fill.get()
  }
}
