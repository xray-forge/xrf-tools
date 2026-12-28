use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Automatic exposure of the engine (`r2_tonemap`).
///
/// Each frame its average luminance is measured, and the tonemap's scale moves towards `middle_gray / luminance`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderExposureSettings {
  /// Whether exposure adapts to the brightness of the frame (`r2_tonemap`). When off it stays at a daylight value,
  /// which the compensation shifts in linear light.
  pub is_enabled: bool,
  /// Strength of the adaptation, from 0 for none to 1 for full (`r2_tonemap_amount`).
  #[setting(min = 0, max = 1)]
  pub amount: f32,
  /// Luminance the frame is brought towards (`r2_tonemap_middlegray`).
  #[setting(min = 0, max = 2)]
  pub middle_gray: f32,
  /// Lowest luminance used, so a black frame is not brightened without limit (`r2_tonemap_lowlum`).
  #[setting(min = 0.0001, max = 1)]
  pub low_luminance: f32,
  /// Speed at which exposure follows the frame (`r2_tonemap_adaptation`).
  #[setting(min = 0.01, max = 10)]
  pub adaptation: f32,
  /// Exposure compensation in stops, in linear light only; positive brightens, negative darkens.
  #[setting(min = -6, max = 6)]
  pub compensation: f32,
  /// Share of the adaptation's brightening that the sky and the fog take, at the anchored light level only.
  ///
  /// At 1 they brighten as much as the land, as in X-Ray; at 0 a night's sky stays as dark as it is painted.
  #[setting(min = 0, max = 1)]
  pub sky_adaptation: f32,
}

impl Default for RenderExposureSettings {
  /// Returns the vanilla engine's settings, except `sky_adaptation`: the engine brightens the sky with the land.
  fn default() -> Self {
    Self {
      is_enabled: true,
      amount: 0.7,
      middle_gray: 1.0,
      low_luminance: 0.0001,
      adaptation: 1.0,
      compensation: 0.0,
      sky_adaptation: 0.2,
    }
  }
}
