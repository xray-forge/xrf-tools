use serde::Serialize;

use crate::structure::LtxStructureParent;

/// One section header, with the parents it names.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxStructureSection {
  /// One-based line the header was written on.
  pub line: u32,
  /// Name exactly as bracketed, padding included: `[ wpn_base ]` is not `[wpn_base]`, and nothing inherits it.
  pub name: String,
  /// Operation prefix of the header: empty, `!`, `@` or `!!`.
  pub operation: String,
  pub parents: Vec<LtxStructureParent>,
}
