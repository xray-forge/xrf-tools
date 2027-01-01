use serde::Serialize;

/// File of a level that is there and does not read, so what it holds is left out.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableLevelFile {
  /// Name of the file in the level's directory.
  pub name: &'static str,
  pub reason: String,
}
