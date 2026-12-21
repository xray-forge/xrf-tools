use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// How the sun's light shafts are drawn, beside the view's switch for them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderSunShafts {
  /// Steps along a ray `accum_volumetric_sun` takes, within `STEPS_RANGE`; the engines' `r2_sunshafts_quality` steps
  /// 20, 20 and 40 on the vanilla engine, 15, 25 and 30 on the extended one.
  #[setting(min = RenderSunShafts::STEPS_RANGE.0, max = RenderSunShafts::STEPS_RANGE.1)]
  pub steps: u32,
  /// `r2_sunshafts_min`, from zero to a half: the floor the keyframes' density is lifted from; zero draws it as it is.
  #[setting(min = 0, max = 0.5)]
  pub minimum: f32,
}

impl Default for RenderSunShafts {
  /// The extended engine's high quality, and no floor.
  fn default() -> Self {
    Self {
      steps: Self::STEPS,
      minimum: 0.0,
    }
  }
}

impl RenderSunShafts {
  /// The steps by default, and the least and most there may be.
  pub const STEPS: u32 = 30;
  pub const STEPS_RANGE: (u32, u32) = (8, 64);
}
