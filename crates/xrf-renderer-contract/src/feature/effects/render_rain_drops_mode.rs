use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rendering method of falling rain.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderRainDropsMode {
  /// X-Ray's streaks: the rain texture tinted by the weather's rain colour.
  #[default]
  Streaks,
  /// Thin drops that refract a blurred copy of the scene and glint with the light around them, with splashes that
  /// refract the surface they land on. They fall slower where the camera looks.
  RefractiveDrops,
}
