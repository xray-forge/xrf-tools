use serde::Serialize;

use crate::parts::LevelTextureReference;

/// Weather texture named by the game's cycles and effects.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeatherTexture {
  /// Reference and its resolution in the level's texture scope.
  pub texture: LevelTextureReference,
  /// Number of cycle and effect keyframes naming the texture.
  pub uses: u32,
}
