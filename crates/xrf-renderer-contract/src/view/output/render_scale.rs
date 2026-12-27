use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Quality mode of the upscaler, by the ratio of the viewport's side to the drawn side.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderScale {
  /// The viewport's own size.
  #[default]
  Native,
  /// About three quarters of each side, a ratio of 1.3.
  UltraQuality,
  /// Two thirds of each side, a ratio of 1.5.
  Quality,
  /// About 59% of each side, a ratio of 1.7.
  Balanced,
  /// Half of each side, a ratio of 2.
  Performance,
  /// A third of each side, a ratio of 3.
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
