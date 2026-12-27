use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Rendering method of light scattered by the air.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderVolumetricMode {
  /// X-Ray's shafts: the sun's are marched along each pixel's ray, and shadowed lamps draw slices.
  #[default]
  Shafts,
  /// A grid along the view (froxels) in which the sun and every local light scatter, shadowed and accumulated over
  /// frames.
  Froxels,
}
