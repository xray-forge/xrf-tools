use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Space a view computes its light in.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderColorSpace {
  /// Display-encoded values, as every X-Ray renderer lights: textures, weather colours and lamps are used as stored.
  #[default]
  Gamma,
  /// Linear light: colours are decoded before lighting, and the frame is shown through a display transform.
  ///
  /// Textures and irradiance cubes are decoded by a 2.2 power. Weather and lamp colours are decoded in hue only, so
  /// they keep the strength the game balanced them at.
  Linear,
}
