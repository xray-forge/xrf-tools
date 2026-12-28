use serde::{Deserialize, Serialize};

/// File a scene was decompiled from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneSource {
  /// Name in the level's directory, such as `level.ps_static`, or a library's file name.
  pub file: String,
  /// `ContentKey` digest in lowercase hex.
  pub digest: String,
}
