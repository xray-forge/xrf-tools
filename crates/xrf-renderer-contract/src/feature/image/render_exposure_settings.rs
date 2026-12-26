use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Automatic exposure of the engine (`r2_tonemap`).
///
/// Each frame its average luminance is measured, and the tonemap's scale moves towards `middle_gray / luminance`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderExposureSettings {
  /// Whether exposure adapts; when off the scale is 1, the engine's value at noon.
  pub is_enabled: bool,
  /// `r2_tonemap_amount`: strength of the adaptation, from 0 for none to 1 for full.
  #[setting(min = 0, max = 1)]
  pub amount: f32,
  /// `r2_tonemap_middlegray`: luminance the frame is brought towards.
  #[setting(min = 0, max = 2)]
  pub middle_gray: f32,
  /// `r2_tonemap_lowlum`: lowest luminance used, so a black frame is not brightened without limit.
  #[setting(min = 0.0001, max = 1)]
  pub low_luminance: f32,
  /// `r2_tonemap_adaptation`: speed at which the scale follows the frame.
  #[setting(min = 0.01, max = 10)]
  pub adaptation: f32,
  /// Exposure compensation of linear lighting in stops; positive brightens, negative darkens. The engine's exposure
  /// ignores it.
  #[setting(min = -6, max = 6)]
  pub compensation: f32,
}

impl Default for RenderExposureSettings {
  /// Returns the vanilla engine's settings.
  fn default() -> Self {
    Self {
      is_enabled: true,
      amount: 0.7,
      middle_gray: 1.0,
      low_luminance: 0.0001,
      adaptation: 1.0,
      compensation: 0.0,
    }
  }
}
