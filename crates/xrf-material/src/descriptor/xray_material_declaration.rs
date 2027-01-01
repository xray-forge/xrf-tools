use serde::Serialize;

use crate::descriptor::XrayBumpMode;

/// Bump declaration of a texture's descriptor, as the engine reads it.
///
/// Every variant except [`Self::Declared`] renders flat. They are kept apart because each has a different fix.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum XrayMaterialDeclaration {
  /// No searched root has a `.thm` for the texture.
  NoDescriptor,
  /// A `.thm` was found but could not be parsed.
  Unreadable { reason: String },
  /// The texture type is one `LoadTHM` skips whole (`TextureDescrManager.cpp`), so its bump chunk is never read.
  ///
  /// `declared_bump` is the name in that chunk when it declares a usable bump.
  TypeDisqualified {
    texture_type: u32,
    label: String,
    declared_bump: Option<String>,
  },
  /// The descriptor has no bump chunk.
  NoBumpChunk,
  /// The bump mode is `none`, or the reserved value the engine clamps to it (`ETextureParams.cpp:77`).
  Disabled { mode: u32 },
  /// The mode asks for a bump but the name is empty, so `bump_exist()` is false and the flat shader is used.
  EmptyName { mode: XrayBumpMode },
  /// The descriptor names a bump, which the renderer tries to bind.
  Declared { mode: XrayBumpMode, name: String },
}
