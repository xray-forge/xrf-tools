use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::weather::water::render_refractive_water_settings::RenderRefractiveWaterSettings;
use crate::feature::weather::water::render_water_mode::RenderWaterMode;

/// Settings of water (`water.vs`, `water.ps`, `waterd.ps`).
///
/// The defaults are the engine's constants from `shared/waterconfig.h` and `def_distort`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderWaterSettings {
  /// Whether water is drawn; when off, what lies under it shows.
  pub is_enabled: bool,
  /// Rendering method; `refractive` holds the settings of refractive water.
  pub mode: RenderWaterMode,
  /// `r2_soft_water`: whether the water fades and darkens with the depth behind it and lays foam in the shallows.
  pub is_soft: bool,
  /// Whether water distorts what is seen through it.
  pub is_distorted: bool,
  /// Wave height of engine water in metres (`W_POSITION_SHIFT_HEIGHT`, 1/60 rounded to the setting's step).
  ///
  /// Refractive water has a flat surface and waves in its textures only.
  #[setting(min = 0, max = 0.2)]
  pub wave_height: f32,
  /// `W_POSITION_SHIFT_SPEED`: speed of the engine water's waves.
  #[setting(min = 0, max = 100)]
  pub wave_speed: f32,
  /// Scroll speed of the two normal layers; 1 is the engine's.
  #[setting(min = 0, max = 4)]
  pub ripple: f32,
  /// Strength of the sky's reflection; 1 is the engine's.
  #[setting(min = 0, max = 4)]
  pub reflection: f32,
  /// `def_distort`: largest shift of a distorted picture, as a share of the screen; it also applies to distorting
  /// particles.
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
