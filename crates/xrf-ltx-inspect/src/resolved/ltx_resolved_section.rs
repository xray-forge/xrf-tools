use serde::Serialize;

use crate::resolved::LtxResolvedField;

/// One resolved section, with its fields and their origins.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxResolvedSection {
  /// Engine identity of the entry point the section was resolved from.
  pub entry: String,
  pub name: String,
  /// Parents the header declared, read back from the declaring config.
  pub parents: Vec<String>,
  /// Engine identity of the config whose header declared the section, where the dialect stamped one.
  pub origin: Option<String>,
  /// Fields in resolved order: inherited ones first, then the section's own as written.
  pub fields: Vec<LtxResolvedField>,
}
