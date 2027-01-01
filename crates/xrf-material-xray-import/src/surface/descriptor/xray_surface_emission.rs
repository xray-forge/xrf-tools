use serde::Serialize;
use xrf_material::StandardMaterial;

/// Light that a self-lit surface writes into the light buffer, before the lights are added.
///
/// Its script has `emissive(true)` in the base pass and one of the engine's emissive programs in `l_special`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XraySurfaceEmission {
  /// `accum_emissive.ps` of `models\selflight`: 16 in every channel, specular included, which washes out all but pure
  /// colours to white.
  Bright,
  /// `accum_emissivel.ps` of `models\selflightl`: 1 in colour and 0 in specular, which shows the albedo unchanged.
  Dim,
}

impl XraySurfaceEmission {
  /// Returns the light written into each colour channel.
  pub const fn get_light(self) -> f32 {
    match self {
      Self::Bright => StandardMaterial::MAX_EMISSION,
      Self::Dim => 1.0,
    }
  }
}
