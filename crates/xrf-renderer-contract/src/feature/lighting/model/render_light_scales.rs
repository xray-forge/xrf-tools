use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Console multipliers of the weather's light, within the ranges `xrRender_console.cpp` registers.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLightScales {
  /// Multiplier of the sun's colour (`r2_sun_lumscale`).
  #[setting(min = -1, max = 3)]
  pub sun: f32,
  /// Multiplier of the light from the sky's hemisphere (`r2_sun_lumscale_hemi`).
  #[setting(min = 0, max = 3)]
  pub hemi: f32,
  /// Multiplier of the ambient light (`r2_sun_lumscale_amb`).
  #[setting(min = 0, max = 3)]
  pub ambient: f32,
}

impl Default for RenderLightScales {
  /// Returns 1 for every light, as in the engine.
  fn default() -> Self {
    Self {
      sun: 1.0,
      hemi: 1.0,
      ambient: 1.0,
    }
  }
}
