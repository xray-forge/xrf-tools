use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// How a game's console scales the weather's light (`r2_sun_lumscale`, `r2_sun_lumscale_hemi`,
/// `r2_sun_lumscale_amb`): the sun's colour, and the hemisphere and the ambient the deferred frame is combined with,
/// each held to the range `xrRender_console.cpp` registers.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderLightScales {
  #[setting(min = -1, max = 3)]
  pub sun: f32,
  #[setting(min = 0, max = 3)]
  pub hemi: f32,
  #[setting(min = 0, max = 3)]
  pub ambient: f32,
}

impl Default for RenderLightScales {
  /// The engine's own: nothing scaled.
  fn default() -> Self {
    Self {
      sun: 1.0,
      hemi: 1.0,
      ambient: 1.0,
    }
  }
}
