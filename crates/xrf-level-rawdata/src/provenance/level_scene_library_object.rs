use serde::{Deserialize, Serialize};

/// One library object a decompile copied beside the scene's objects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneLibraryObject {
  /// Its reference, the path it is copied to under `$objects$` without the extension.
  pub reference: String,
  /// The digest of the file copied (`ContentKey`), lowercase hex.
  pub digest: String,
}
