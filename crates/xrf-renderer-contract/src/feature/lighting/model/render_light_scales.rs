use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Multipliers of the weather's light.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLightScales {
  /// Multiplier of the sun's colour.
  #[setting(min = -1, max = 3)]
  pub sun: f32,
  /// Multiplier of the sky's light.
  #[setting(min = 0, max = 3)]
  pub sky_light: f32,
  /// Multiplier of the ambient light.
  #[setting(min = 0, max = 3)]
  pub ambient: f32,
}

impl Default for RenderLightScales {
  /// Returns 1 for every light.
  fn default() -> Self {
    Self {
      sun: 1.0,
      sky_light: 1.0,
      ambient: 1.0,
    }
  }
}
