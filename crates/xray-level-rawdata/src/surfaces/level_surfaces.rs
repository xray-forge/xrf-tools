use serde::{Deserialize, Serialize};

/// Source of a decompiled level's game materials and compiler shaders.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelSurfaces {
  /// Infers the game material from the collision face under each face, and a compiler shader that fits the level.
  #[default]
  Infer,
  /// Uses `default` for both, as a new surface in the Actor Editor does.
  Defaults,
}
