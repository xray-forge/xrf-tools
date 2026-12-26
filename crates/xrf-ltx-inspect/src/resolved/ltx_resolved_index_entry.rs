use serde::Serialize;

/// One resolved section as the index lists it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxResolvedIndexEntry {
  pub name: String,
  /// Parents the header declared, read back from the declaring config because resolving flattens inheritance.
  pub parents: Vec<String>,
  pub field_count: usize,
  /// Engine identity of the config whose header declared the section, where the dialect stamped one.
  pub origin: Option<String>,
}
