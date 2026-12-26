use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Quality mode of the upscaler, by the ratio of the viewport's side to the drawn side.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderScale {
  #[default]
  Native,
  /// Ratio 1.3: about three quarters of each side.
  UltraQuality,
  /// Ratio 1.5: two thirds of each side.
  Quality,
  /// Ratio 1.7: about 59% of each side.
  Balanced,
  /// Ratio 2: half of each side.
  Performance,
  /// Ratio 3: a third of each side.
  UltraPerformance,
}

impl RenderScale {
  /// Returns the ratio of the viewport's side to the drawn side.
  pub fn get_ratio(self) -> f32 {
    match self {
      Self::Native => 1.0,
      Self::UltraQuality => 1.3,
      Self::Quality => 1.5,
      Self::Balanced => 1.7,
      Self::Performance => 2.0,
      Self::UltraPerformance => 3.0,
    }
  }

  /// Returns the drawn pixels for a viewport side of `side` pixels, at least one.
  ///
  /// The result is truncated as FSR and DLSS do for their own render sizes, so it stays in DLSS's allowed ranges; Ultra
  /// Performance allows a single size.
  pub fn get_drawn(self, side: u32) -> u32 {
    ((side as f32 / self.get_ratio()) as u32).clamp(1, side.max(1))
  }
}
