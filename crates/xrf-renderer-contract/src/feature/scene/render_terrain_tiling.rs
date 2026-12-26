use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Tiling of a terrain's four detail textures over the ground.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum RenderTerrainTiling {
  /// Plain repeat every few metres, as in the engines.
  #[default]
  Engine,
  /// Hex tiling (Mikkelsen, "Practical Real-Time Hex-Tiling", JCGT 2022), which hides the repeat.
  ///
  /// Each detail is read in three randomly offset and turned copies, blended over a grid of hexagons.
  HexTiling,
}
