use serde::Serialize;

use crate::parts::LevelMapArea;

/// PDA map placement from `[level_map]` in the level's `level.ltx`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMapDescription {
  /// Ground the map covers (`bound_rect`).
  pub area: LevelMapArea,
  /// Map texture (`texture`), if named.
  pub texture: Option<String>,
}
