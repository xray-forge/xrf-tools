use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::scene::render_parallax_mode::RenderParallaxMode;

/// Settings of parallax, the depth that surfaces show from their height maps.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderParallaxSettings {
  /// Parallax method of the level's surfaces, either X-Ray's steep parallax or parallax occlusion, which also covers
  /// terrain.
  pub mode: RenderParallaxMode,
  /// Whether level surfaces whose texture asks for it draw steep parallax (`r2_steep_parallax`).
  pub is_steep: bool,
  /// Most steps of an occlusion march, taken at grazing angles; looking straight down takes three.
  #[setting(min = 1, max = 64, recommended = [8, 32])]
  pub steps: u32,
  /// Distance to which parallax occlusion is drawn on terrain, in metres, fading over the last fifth.
  #[setting(min = 0, max = 100)]
  pub range: f32,
  /// Depth of parallax occlusion on terrain, in the detail's texture coordinates.
  #[setting(min = 0, max = 0.2)]
  pub height: f32,
  /// Whether a march is refined by halving its last step three times.
  pub is_refined: bool,
  /// Strength of the shadow the relief casts into its own hollows, from 0 for none to 1 for full.
  #[setting(min = 0, max = 1)]
  pub shadow: f32,
  /// Strength of blending terrain layers by height, so the highest shows through; 0 blends by the terrain mask alone.
  #[setting(min = 0, max = 1)]
  pub blending: f32,
  /// Darkness of the hollows in the relief and of the pores its smoothing fills; 1 is the designed strength, 0 for none,
  /// 2 the most.
  #[setting(min = 0, max = 2)]
  pub cavity: f32,
  /// Depth of parallax occlusion on level surfaces whose texture asks for parallax, in its own texture coordinates.
  ///
  /// It is held to 20 cm where a repeat of the texture spans so far that it would reach deeper.
  #[setting(min = 0, max = 0.1)]
  pub surface_height: f32,
  /// Distance to which parallax occlusion is drawn on level surfaces, in metres.
  #[setting(min = 0, max = 100)]
  pub surface_range: f32,
  /// Width of the slope that ragged edges in a level surface's heights are smoothed to, as a share of the relief's
  /// depth; 0 keeps the heights as authored.
  ///
  /// The width is taken up to a whole mip level, so it changes at a doubling.
  #[setting(min = 0, max = 1)]
  pub surface_smoothing: f32,
}

impl Default for RenderParallaxSettings {
  /// Returns the engines' steep parallax, on as in the extended engine's high and extreme presets.
  ///
  /// Parallax occlusion has settings for when it is drawn. A surface's heights are smoothed over a tenth of its depth:
  /// at none a low look smears ragged edges into lobes, and at a quarter a slab's grooves flatten into ridges.
  fn default() -> Self {
    Self {
      mode: RenderParallaxMode::Steep,
      is_steep: true,
      steps: 8,
      range: 60.0,
      height: 0.02,
      is_refined: true,
      shadow: 1.0,
      blending: 0.5,
      cavity: 1.0,
      surface_height: 0.02,
      surface_range: 60.0,
      surface_smoothing: 0.1,
    }
  }
}

impl RenderParallaxSettings {
  /// Returns whether parallax occlusion is drawn: the mode is on, and its range, height and steps are above zero.
  pub fn is_occlusion(&self) -> bool {
    self.mode == RenderParallaxMode::Occlusion && self.range > 0.0 && self.height > 0.0 && self.steps > 0
  }
}
