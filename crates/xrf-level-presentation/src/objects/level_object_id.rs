use serde::{Deserialize, Serialize};
use xray_spawn::GameVertexId;

use crate::objects::LevelPlacementFile;

/// Id of a level object while the level is open, derived from its source.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "source", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelObjectId {
  /// Spawn object by index.
  Spawn { index: u32 },
  /// Patrol path starting on the level, by index in spawn order.
  Patrol { path: u32 },
  /// Patrol point by index along its path.
  PatrolPoint { path: u32, point: u32 },
  /// Game graph vertex on the level, by id.
  GraphPoint { vertex: GameVertexId },
  /// Companion file record by index.
  Placement { file: LevelPlacementFile, index: u32 },
  /// Static light by index in the bundle.
  Light { index: u32 },
}
