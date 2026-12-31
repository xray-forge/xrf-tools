use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::weather::water::render_refractive_water_settings::RenderRefractiveWaterSettings;
use crate::feature::weather::water::render_water_mode::RenderWaterMode;

/// Settings of water (`water.vs`, `water.ps`, `waterd.ps`).
///
/// The defaults are the engine's constants from `shared/waterconfig.h` and `def_distort`, with the wave height of 1/60
/// rounded to the setting's step.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderWaterSettings {
  /// Whether water is drawn; when off, what lies under it shows.
  pub is_enabled: bool,
  /// Rendering method of water: X-Ray's, which reflects the sky, refractive water, which has settings of its own, or a
  /// flat colour.
  pub mode: RenderWaterMode,
  /// Whether the water fades and darkens with the depth behind it and lays foam in the shallows (`r2_soft_water`).
  ///
  /// Flat colour water always fades at the shore, and has no foam.
  pub is_soft: bool,
  /// Whether X-Ray's water distorts what is seen through it; no other water does.
  pub is_distorted: bool,
  /// Wave height of X-Ray's water, in metres (`W_POSITION_SHIFT_HEIGHT`).
  ///
  /// Refractive water has a flat surface and waves in its textures only, and flat colour water has no waves.
  #[setting(min = 0, max = 0.2)]
  pub wave_height: f32,
  /// Speed of the waves of X-Ray's water (`W_POSITION_SHIFT_SPEED`).
  #[setting(min = 0, max = 100)]
  pub wave_speed: f32,
  /// Scroll speed of the two normal layers; 1 is X-Ray's.
  #[setting(min = 0, max = 4)]
  pub ripple: f32,
  /// Strength of the sky's reflection; 1 is X-Ray's.
  #[setting(min = 0, max = 4)]
  pub reflection: f32,
  /// Largest shift of what is seen through distorting water and particles, as a share of the screen (`def_distort`).
  #[setting(min = 0, max = 0.2)]
  pub distortion: f32,
  pub refractive: RenderRefractiveWaterSettings,
}

impl Default for RenderWaterSettings {
  /// Returns the engine's water.
  fn default() -> Self {
    Self {
      is_enabled: true,
      mode: RenderWaterMode::SkyReflection,
      is_soft: true,
      is_distorted: true,
      wave_height: 0.017,
      wave_speed: 25.0,
      ripple: 1.0,
      reflection: 1.0,
      distortion: 0.05,
      refractive: RenderRefractiveWaterSettings::default(),
    }
  }
}
