use serde::Serialize;

/// One parent named by a section header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxStructureParent {
  pub name: String,
  /// Whether the resolution holds a section of this name.
  pub resolves: bool,
}
