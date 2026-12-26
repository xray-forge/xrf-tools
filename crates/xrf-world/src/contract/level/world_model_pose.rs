use serde::{Deserialize, Serialize};

/// Pose of a viewport's skinned models: one frame of a motion or the bind pose, with some bones collapsed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldModelPose {
  /// Motion name; `None` for the bind pose.
  pub motion: Option<String>,
  /// Frame of the motion; one outside it shows the bind pose.
  pub frame: u32,
  /// Indices of the bones collapsed to nothing, which must include their descendants.
  pub hidden_bones: Vec<u32>,
}
