use serde::Serialize;

use crate::parts::LevelTextureReference;

/// Weather texture available to hand-set keyframes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeatherTexture {
  /// Reference and its resolution beside the level.
  pub texture: LevelTextureReference,
  /// Number of cycle and effect keyframes naming it.
  pub uses: u32,
}
