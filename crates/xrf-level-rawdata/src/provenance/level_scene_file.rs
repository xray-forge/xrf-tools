use serde::{Deserialize, Serialize};

/// File the decompile wrote, and the compiled files it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneFile {
  /// Path relative to the directory of the scene's main file, such as `labx8/ps.part`.
  pub written: String,
  pub sources: Vec<String>,
}
