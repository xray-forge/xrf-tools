use serde::Serialize;

use crate::structure::{LtxStructureParent, LtxStructureScheme};

/// One section header, with the parents and scheme the resolution gives it.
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
  /// The scheme the resolved section is bound to, directly or through a parent.
  pub scheme: Option<LtxStructureScheme>,
}
