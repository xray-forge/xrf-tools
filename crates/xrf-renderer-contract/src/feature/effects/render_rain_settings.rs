use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::effects::render_rain_drops_mode::RenderRainDropsMode;
use crate::feature::effects::render_rain_mode::RenderRainMode;

/// Settings of falling rain, wet surfaces and puddles.
///
/// At the farthest `ring_distance` a ring is a pixel or two wide, and at half size its waves still span a few texels.
/// `distance` stops at the widest grass radius. At the highest `pace` a moderate rain fills puddles in seconds.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderRainSettings {
  /// Wetness that rain leaves, either X-Ray's wet surfaces alone or puddles as well.
  pub mode: RenderRainMode,
  /// Rendering method of falling rain, either X-Ray's streaks or drops that refract the scene; independent of the
  /// wetness it leaves.
  pub drops: RenderRainDropsMode,
  /// Side of the square around the camera in which refractive drops fall, in metres; they thin out past 15 metres.
  #[setting(min = 5, max = 150)]
  pub drop_square: f32,
  /// Distance to which rings of refractive drops ripple water and puddles, in metres, fading over the last fifth.
  #[setting(min = 0, max = 300)]
  pub ring_distance: f32,
  /// Strength of the rings of refractive drops; 1 is the designed strength.
  #[setting(min = 0, max = 3)]
  pub ring_strength: f32,
  /// Width of the rings of refractive drops and the length of their waves; 1 is the designed size.
  #[setting(min = 0.5, max = 2)]
  pub ring_size: f32,
  /// Share of puddle sites that hold a puddle: 0 for none, 1 for about 7 in 10, 2 for nearly all.
  #[setting(min = 0, max = 2)]
  pub puddles: f32,
  /// Strength of the puddles' reflections; 0.4 reflects as water does.
  #[setting(min = 0, max = 1)]
  pub reflectivity: f32,
  /// Strength of rain ripples on wet surfaces and puddles; 1 is the designed strength.
  #[setting(min = 0, max = 2)]
  pub ripples: f32,
  /// Speed at which the level wets and dries and its puddles fill and drain, as a multiple of the game's.
  #[setting(min = 1, max = 100, integer)]
  pub pace: f32,
  /// Distance to which puddles are drawn, in metres, fading over the last sixth.
  #[setting(min = 30, max = 450, integer)]
  pub distance: f32,
  /// Whether puddles fill the relief of parallax-occluded ground from its hollows up, with shores that follow it.
  pub is_relief_flooded: bool,
}

impl Default for RenderRainSettings {
  /// Returns the engine's streaks and wetting, without puddles or refractive drops.
  fn default() -> Self {
    Self {
      mode: RenderRainMode::WetSurfaces,
      drops: RenderRainDropsMode::Streaks,
      drop_square: 30.0,
      ring_distance: 75.0,
      ring_strength: 1.0,
      ring_size: 1.0,
      puddles: 0.5,
      reflectivity: 0.4,
      ripples: 1.0,
      pace: 1.0,
      distance: 300.0,
      is_relief_flooded: true,
    }
  }
}

impl RenderRainSettings {
  pub fn is_puddled(&self) -> bool {
    self.mode == RenderRainMode::Puddles
  }

  pub fn is_drops_refractive(&self) -> bool {
    self.drops == RenderRainDropsMode::RefractiveDrops
  }
}
