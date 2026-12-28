use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Density of the sun's light shafts; a view switches them on through `RenderShowFlags::is_sun_shafted`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderSunShafts {
  /// Lowest density of the shafts, whatever the weather sets; 0 keeps the weather's (`r2_sunshafts_min`).
  #[setting(min = 0, max = 0.5)]
  pub minimum: f32,
}
