use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Grading of linear lighting's frame in scene-referred light, before the display transform; 1 leaves either unchanged.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGradingSettings {
  // Contrast is a power of luminance around middle grey. Saturation mixes a colour with its own luminance, so 0 is
  // grey.
  #[setting(min = 0.5, max = 2)]
  pub contrast: f32,
  #[setting(min = 0, max = 2)]
  pub saturation: f32,
}

impl Default for RenderGradingSettings {
  /// Returns settings that grade nothing.
  fn default() -> Self {
    Self {
      contrast: 1.0,
      saturation: 1.0,
    }
  }
}
