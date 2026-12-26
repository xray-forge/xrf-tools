use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rendering method of light scattered by the air.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderVolumetricMode {
  /// Engine shafts: the sun's are marched along each pixel's ray, and shadowed lamps draw slices.
  #[default]
  Shafts,
  /// Froxel volume: the sun and every local light scatter in one grid along the view, shadowed and accumulated over
  /// frames.
  Froxels,
}
