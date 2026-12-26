use serde::Serialize;

/// Part file of a scene's tool, including one the editor skips.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenePartFileDescription {
  /// File name: `<tool>.part`, or a numbered one after it.
  pub name: String,
  /// File size in bytes.
  pub size: u64,
  /// GUID of the scene the file was saved for, as `g0:g1`; absent for a file that does not read as a part.
  pub guid: Option<String>,
}
