use serde::Serialize;

use crate::describe::description::ArchiveReference;
use crate::describe::level::bundle::ArchiveLevelShader;

/// Content of one shader table row, in the three forms the renderer tells apart.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchiveLevelEntry {
  // Empty name, which the renderer skips. Every shipped level has exactly one, at row zero.
  Skipped,
  // Name without a `/`. The renderer uses its `strchr` result without a null check, so such a row crashes the game.
  // None of the 15,283 checked rows is one.
  Unusable {
    raw: String,
  },
  Drawn {
    shader: ArchiveLevelShader,
    textures: Vec<ArchiveReference>,
  },
}
