use serde::Serialize;

use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// One bone of a visual's skeleton.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualBone {
  pub name: String,
  pub parent: String,
  /// Index of the parent in the same list, or `None` for a root or an unknown parent name.
  pub parent_index: Option<u32>,
  /// Bind transform in model space, or `None` when the file has no IK chunk.
  pub bind_transform: Option<VisualTransform>,
}
