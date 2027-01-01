use serde::Serialize;

use crate::descriptor::XrayMaterialBump;

/// Detail texture that modulates a surface's diffuse colour.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XraySurfaceDetail {
  /// Engine path of the detail texture, without extension.
  pub reference: String,
  /// Number of repeats across the surface's base coordinate, `dt_params.xyz` (`TextureDescrManager.cpp`).
  pub scale: f32,
  /// Bump pair of the detail texture, added to the surface's (`uber_deffer.cpp`, `_db`); `None` unless the detail's
  /// usage includes bump and the surface has a pair of its own.
  pub bump: Option<XrayMaterialBump>,
}
