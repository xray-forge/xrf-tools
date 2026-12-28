use serde::{Deserialize, Serialize};

/// Library object copied beside the scene's objects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneLibraryObject {
  /// Reference, the path it is copied to under `$objects$` without the extension.
  pub reference: String,
  /// `ContentKey` digest of the file in lowercase hex.
  pub digest: String,
}
