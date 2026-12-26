use serde::Serialize;

use crate::inventory::LtxInventoryRole;

/// One config and its place in the project.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxInventoryFile {
  /// Lower-case, backslash-separated engine identity.
  pub path: String,
  /// Mount that supplied the config: a directory or an archive volume set.
  pub source: String,
  /// Whether a loose file backs the config, so an editor could write to it.
  pub is_physical: bool,
  /// Configs whose `#include` names it, in project order.
  pub included_by: Vec<String>,
  pub role: LtxInventoryRole,
}
