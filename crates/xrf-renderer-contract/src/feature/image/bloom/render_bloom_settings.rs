use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Settings of the separable bloom, which blurs the bright parts at one fixed size, across and then down.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderBloomSettings {
  /// Whether the separable bloom is drawn; the mip-chain bloom replaces it when that method is chosen.
  pub is_enabled: bool,
  /// Value subtracted from the brightness that scales the blur; a higher one leaves only brighter parts glowing.
  #[setting(min = 0, max = 1)]
  pub threshold: f32,
  /// Blur radius, in texels of the 256 by 256 bloom target.
  #[setting(min = 1, max = 7)]
  pub radius: f32,
  /// Blur strength.
  #[setting(min = 0.05, max = 2)]
  pub strength: f32,
}

impl Default for RenderBloomSettings {
  /// Returns bloom switched off, for a scene whose look sets none.
  fn default() -> Self {
    Self {
      is_enabled: false,
      threshold: 0.00001,
      radius: 3.0,
      strength: 0.7,
    }
  }
}
