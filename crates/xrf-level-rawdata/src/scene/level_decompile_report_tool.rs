use serde::Serialize;

/// Scene tool a decompile wrote, and the size of its part.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileReportTool {
  pub name: String,
  /// Number of objects in a text part, `None` for a binary part.
  pub objects: Option<usize>,
}
