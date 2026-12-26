use serde::Serialize;

use crate::material::{XrayBumpMode, XrayMaterialBumpInput};

/// Bump declaration the engine uses, with both textures it binds.
///
/// The companion is a separate file, found by appending `#` to the name (`uber_deffer.cpp`), so it can be missing while
/// the bump exists.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayMaterialBump {
  pub mode: XrayBumpMode,
  /// Authoring value that the renderer never reads: only `ETextureParams.cpp` uses `bump_virtual_height`, and parallax
  /// depth is the `r2_parallax_h` console variable.
  pub virtual_height: f32,
  /// `normal.gloss`, the texture the declaration names.
  pub bump: XrayMaterialBumpInput,
  /// `normal_error.height`, the declared name with `#` appended.
  pub companion: XrayMaterialBumpInput,
}
