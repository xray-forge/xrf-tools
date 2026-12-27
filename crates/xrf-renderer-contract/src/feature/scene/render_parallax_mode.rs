use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Parallax method of the level's surfaces.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderParallaxMode {
  /// X-Ray's steep parallax, on level surfaces whose texture asks for it and never on terrain.
  #[default]
  Steep,
  /// Parallax occlusion, on terrain too: its layers are marched over their detail heights, shadow themselves and blend
  /// by height.
  Occlusion,
}
