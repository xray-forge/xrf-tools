use serde::{Deserialize, Serialize};

/// Placement of a library object found in the static geometry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneInstancePlacement {
  pub reference: String,
  /// Name of the scene object placing it.
  pub object: String,
  /// Share of its rendered area found in the level, from 0 to 1.
  pub coverage: f64,
  /// Root mean square distance, in metres, between its placed corners and the level's.
  pub error: f64,
  /// Number of level triangles the placement took out of the shells.
  pub triangles: usize,
}
