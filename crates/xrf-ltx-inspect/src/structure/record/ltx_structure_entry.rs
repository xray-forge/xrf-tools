use serde::Serialize;

/// One key written before the first section header, as list configs declare their members.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxStructureEntry {
  /// One-based line the key was written on.
  pub line: u32,
  /// The key as written, which for a list is the whole line.
  pub name: String,
  /// Whether the line has a value; list configs hold bare names.
  pub has_value: bool,
}
