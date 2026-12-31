use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rendering method of water.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderWaterMode {
  /// X-Ray's water, which reflects the sky over its base texture (`water.ps`, `waterd.ps`).
  #[default]
  SkyReflection,
  /// Water that refracts what lies under it, clouds with depth, reflects the scene and has soft edges.
  Refractive,
  /// Still water in the average colour of its base texture, lit by the weather, for a map seen from above.
  FlatColor,
}
