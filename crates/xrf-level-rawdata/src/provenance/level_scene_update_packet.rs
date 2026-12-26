use serde::{Deserialize, Serialize};

/// Update packet of a game spawn object where it differs from a fresh entity's.
///
/// The scene keeps only spawn packets, so a game spawn rebuilt from it loses this one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneUpdatePacket {
  pub object: String,
  /// Bytes after the packet's length and `M_UPDATE`, in lowercase hex.
  pub bytes: String,
}
