use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Grading of linear lighting's frame in scene-referred light, before the display transform; 1 leaves either unchanged.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderGradingSettings {
  /// Contrast in linear light, as a power of luminance around middle grey; 1 leaves it unchanged.
  #[setting(min = 0.5, max = 2)]
  pub contrast: f32,
  /// Saturation in linear light, mixed with a colour's own luminance; 0 is grey, 1 is unchanged.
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
