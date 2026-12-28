use serde::Serialize;
use xray_editable_level::EditableLevelPart;

/// Format of a tool's part: text with a section per object, or chunks with the tool's own stream.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SceneToolFormat {
  /// Text part of an object tool: scene objects, sectors, spawn points, groups and the rest.
  Object,
  /// Binary part: the AI map, the detail objects and the wall marks.
  Binary,
}

/// Format of a part file, for a tool the editor does not know.
impl From<&EditableLevelPart> for SceneToolFormat {
  fn from(part: &EditableLevelPart) -> Self {
    match part {
      EditableLevelPart::Text(_) => Self::Object,
      EditableLevelPart::Binary(_) => Self::Binary,
    }
  }
}
