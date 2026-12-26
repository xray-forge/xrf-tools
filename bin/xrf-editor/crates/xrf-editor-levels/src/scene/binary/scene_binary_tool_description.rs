use serde::Serialize;

/// Counts of one binary tool's contents, tagged `tool` with the tool's part file name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "tool", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub(crate) enum SceneBinaryToolDescription {
  /// AI map nodes of `ai_map.part`.
  AiMap { nodes: u32 },
  /// Detail objects of `detail_object.part`, and the grid slots that plant them.
  DetailObject { objects: u32, slots: u32 },
  /// Wall marks of `wallmark.part`, in slots of one shader and texture each.
  Wallmark { slots: u32, marks: u32 },
}
