use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Corrections of the finished frame: its exposure, gamma, saturation and colour grading.
///
/// The bounds keep the gamma above zero.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderImageCorrections {
  /// Multiplier of the frame's brightness.
  #[setting(min = 0.5, max = 4)]
  pub exposure: f32,
  /// Gamma of the frame, applied as the power `1 / gamma`; higher brightens the mid tones.
  #[setting(min = 0.5, max = 2.2)]
  pub gamma: f32,
  /// Saturation of the frame: 0 is grey, 1 is unchanged.
  #[setting(min = 0, max = 2)]
  pub saturation: f32,
  /// Colour the mid tones are graded towards; black grades nothing.
  #[setting(list, min = 0, max = 1)]
  pub grading: [f32; 3],
}

impl Default for RenderImageCorrections {
  /// Returns settings that correct nothing.
  fn default() -> Self {
    Self {
      exposure: 1.0,
      gamma: 1.0,
      saturation: 1.0,
      grading: [0.0; 3],
    }
  }
}
