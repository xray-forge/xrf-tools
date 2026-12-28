use serde::{Deserialize, Serialize};

/// Object written for a level's static geometry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneGeometryObject {
  /// Path under `$objects$` without the extension.
  pub reference: String,
  /// Compiled file it came from, by path in the level's directory, such as `level.geom`.
  pub source: String,
}
