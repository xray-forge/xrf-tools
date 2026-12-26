use serde::{Deserialize, Serialize};

/// Clock control of a viewport's weather.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldWeatherControl {
  /// Game seconds per real second, the engine's time factor.
  pub factor: f32,
  pub is_paused: bool,
  /// Whether a vanilla cycle places the sun astronomically instead of by its keyframes.
  pub is_dynamic_sun: bool,
}

impl Default for WorldWeatherControl {
  /// Returns a paused clock at the engine's time factor, with the sun placed by the keyframes.
  fn default() -> Self {
    Self {
      factor: 12.0,
      is_paused: true,
      is_dynamic_sun: false,
    }
  }
}
