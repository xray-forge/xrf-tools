use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::weather::water::render_refractive_water_settings::RenderRefractiveWaterSettings;
use crate::feature::weather::water::render_water_mode::RenderWaterMode;

/// Settings of water.
///
/// The default wave height is 1/60 of a metre, rounded to the setting's step.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderWaterSettings {
  /// Whether water is drawn; when off, what lies under it shows.
  pub is_enabled: bool,
  /// Rendering method of water: one that reflects the sky over its texture, refractive water, which has settings of its
  /// own, or a flat colour.
  pub mode: RenderWaterMode,
  /// Whether the water fades and darkens with the depth behind it and lays foam in the shallows.
  ///
  /// Flat colour water always fades at the shore, and has no foam.
  pub is_soft: bool,
  /// Whether Sky reflection water distorts what is seen through it; the other modes ignore this.
  pub is_distorted: bool,
  /// Wave height of Sky reflection water, in metres.
  ///
  /// Refractive water has a flat surface and waves in its textures only, and flat colour water has no waves.
  #[setting(min = 0, max = 0.2)]
  pub wave_height: f32,
  /// Wave speed of Sky reflection water.
  #[setting(min = 0, max = 100)]
  pub wave_speed: f32,
  /// Scroll speed of the two normal layers; 1 is the designed speed.
  #[setting(min = 0, max = 4)]
  pub ripple: f32,
  /// Strength of the sky's reflection; 1 is the designed strength.
  #[setting(min = 0, max = 4)]
  pub reflection: f32,
  /// Largest shift of what is seen through distorting water and particles, as a share of the screen.
  #[setting(min = 0, max = 0.2)]
  pub distortion: f32,
  pub refractive: RenderRefractiveWaterSettings,
}

impl Default for RenderWaterSettings {
  /// Returns water that reflects the sky.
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
