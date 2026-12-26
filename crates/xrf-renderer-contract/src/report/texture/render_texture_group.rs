use serde::{Deserialize, Serialize};

/// Part of a viewport's scene that samples a texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderTextureGroup {
  /// Static surfaces: the level's geometry and the objects on it.
  #[default]
  Surfaces,
  /// Grass only, and none of the surfaces.
  Grass,
}
