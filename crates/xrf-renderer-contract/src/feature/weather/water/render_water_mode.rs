use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rendering method of water.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderWaterMode {
  /// Engine water (`water.ps`, `waterd.ps`), which reflects the sky over its base texture.
  #[default]
  SkyReflection,
  /// Refractive water: it refracts what lies under it, clouds with depth, reflects the scene and has soft edges.
  Refractive,
}
