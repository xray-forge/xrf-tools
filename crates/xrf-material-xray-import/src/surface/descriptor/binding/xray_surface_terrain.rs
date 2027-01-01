use serde::Serialize;

use crate::surface::XraySurfaceTerrainLayer;

/// Terrain layers of `B_BmmD` under the deferred renderers (`Blender_BmmD_deferred.cpp`): four details with bumps,
/// weighted by the four channels of a mask.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySurfaceTerrain {
  /// Mask texture: the base texture's reference with `_mask` appended.
  pub mask: String,
  /// Details weighted by the mask's red, green, blue and alpha, `R2-R` to `R2-A`.
  pub layers: [XraySurfaceTerrainLayer; 4],
}
