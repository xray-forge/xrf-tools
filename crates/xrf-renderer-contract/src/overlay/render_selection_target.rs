use serde::{Deserialize, Serialize};

/// Part of a level that a selection names, as a pick returns it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RenderSelectionTarget {
  /// Spawned object, by its index among the level's spawned objects.
  Spawn { object: u32 },
  /// Compiled surface: one instance of a sector's instanced mesh, or the sector's baked geometry of one shader table
  /// entry.
  Surface {
    sector: u32,
    shader_id: u32,
    mesh: Option<u32>,
    place: Option<u32>,
  },
}
