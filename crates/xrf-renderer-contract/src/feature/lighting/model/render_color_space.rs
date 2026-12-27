use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Space a view computes its light in.
///
/// Under `Linear`, textures and irradiance cubes are decoded by a 2.2 power. Weather and lamp colours are decoded in
/// hue only, so they keep the strength the game balanced them at.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderColorSpace {
  /// Display-encoded values, as X-Ray lights: textures, weather colours and lamps are used as stored.
  #[default]
  Gamma,
  /// Linear light: colours are decoded before lighting, and the frame is shown through the display transform. In
  /// development: its light ratios and tonemap are not calibrated yet.
  Linear,
}
