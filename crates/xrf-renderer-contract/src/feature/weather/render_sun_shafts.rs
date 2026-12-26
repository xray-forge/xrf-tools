use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Quality of the sun's light shafts; a view switches them on through `RenderShowFlags::is_sun_shafted`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderSunShafts {
  /// Steps along each ray in `accum_volumetric_sun`.
  ///
  /// The three `r2_sunshafts_quality` levels take 20, 20 and 40 steps in vanilla, and 15, 25 and 30 in the extended
  /// engine.
  #[setting(min = RenderSunShafts::STEPS_RANGE.0, max = RenderSunShafts::STEPS_RANGE.1)]
  pub steps: u32,
  /// `r2_sunshafts_min`: lowest density of the shafts, whatever the weather sets; 0 keeps the weather's.
  #[setting(min = 0, max = 0.5)]
  pub minimum: f32,
}

impl Default for RenderSunShafts {
  /// Returns the extended engine's high quality, without a minimum density.
  fn default() -> Self {
    Self {
      steps: Self::STEPS,
      minimum: 0.0,
    }
  }
}

impl RenderSunShafts {
  /// Default of `steps`, and its allowed range below.
  pub const STEPS: u32 = 30;
  pub const STEPS_RANGE: (u32, u32) = (8, 64);
}
