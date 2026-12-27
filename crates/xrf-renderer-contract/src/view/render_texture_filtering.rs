use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Texture filtering of a level's surfaces: trilinear, or anisotropic with up to the named number of samples.
///
/// Anisotropic filtering keeps ground and walls sharp at grazing angles.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderTextureFiltering {
  /// Trilinear filtering, which blurs surfaces seen at grazing angles.
  Trilinear,
  /// Anisotropic filtering with up to 2 samples.
  Anisotropic2,
  /// Anisotropic filtering with up to 4 samples.
  Anisotropic4,
  /// Anisotropic filtering with up to 8 samples.
  #[default]
  Anisotropic8,
  /// Anisotropic filtering with up to 16 samples, the sharpest.
  Anisotropic16,
}

impl RenderTextureFiltering {
  /// Returns the sampler's anisotropy clamp, 1 for trilinear.
  pub fn get_anisotropy(self) -> u16 {
    match self {
      Self::Trilinear => 1,
      Self::Anisotropic2 => 2,
      Self::Anisotropic4 => 4,
      Self::Anisotropic8 => 8,
      Self::Anisotropic16 => 16,
    }
  }
}
