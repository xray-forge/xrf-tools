use serde::{Deserialize, Serialize};

/// One object a decompile wrote of a level's static geometry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneGeometryObject {
  /// Its path under `$objects$` without the extension.
  pub reference: String,
  /// The compiled file it came from, by its path in the level's directory, such as `level.geom`.
  pub source: String,
}
