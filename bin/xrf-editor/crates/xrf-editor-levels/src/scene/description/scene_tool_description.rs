use serde::Serialize;

use crate::scene::{ScenePartFileDescription, SceneToolFormat, SceneToolKind};

/// Tool with part files beside the scene.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneToolDescription {
  /// Tool name, which also names its files: `scene_object`, `spawn`, `ai_map` and the rest.
  pub name: String,
  /// Editor tool of that name; absent for a tool the editor does not save.
  pub kind: Option<SceneToolKind>,
  /// Format of the tool's part; absent for an unknown tool whose files do not read.
  pub format: Option<SceneToolFormat>,
  /// Total size of the tool's files, in bytes.
  pub size: u64,
  /// Files in the editor's read order, including those it skips.
  pub files: Vec<ScenePartFileDescription>,
}
