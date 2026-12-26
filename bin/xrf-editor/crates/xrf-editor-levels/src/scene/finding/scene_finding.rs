use serde::Serialize;

use crate::scene::SceneFindingKind;

/// Part or object the Level Editor would skip or refuse; it never stops the scene from opening.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneFinding {
  pub kind: SceneFindingKind,
  /// Tool it belongs to, by the name of its part files: `scene_object`, `spawn`, `ai_map` and the rest.
  pub tool: String,
  /// Part file it was found in, `<tool>.part` or a numbered one; absent when it is about the tool's objects as a whole.
  pub file: Option<String>,
  pub message: String,
}
