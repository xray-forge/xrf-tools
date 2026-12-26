use serde::Serialize;

use crate::resolved::{LtxResolvedDiagnostic, LtxResolvedIndexEntry};

/// Every section of a resolved root, without its fields.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxResolvedIndex {
  /// Engine identity of the resolved entry point.
  pub entry: String,
  /// Name of the dialect that resolved it.
  pub dialect: String,
  /// Sections in the dialect's order: authored order under standard LTX, name order under DLTX.
  pub sections: Vec<LtxResolvedIndexEntry>,
  pub diagnostics: Vec<LtxResolvedDiagnostic>,
}
