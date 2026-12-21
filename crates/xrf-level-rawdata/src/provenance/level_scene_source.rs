use serde::{Deserialize, Serialize};

/// One file a scene was decompiled from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneSource {
  /// Its name in the level's directory, such as `level.ps_static`, or a library's file name.
  pub file: String,
  /// Its digest (`ContentKey`), lowercase hex.
  pub digest: String,
}
