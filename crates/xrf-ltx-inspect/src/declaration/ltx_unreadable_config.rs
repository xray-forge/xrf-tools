use serde::Serialize;

use crate::structure::LtxStructureParseError;

/// Config that did not parse, recorded so the declaration search can continue.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxUnreadableConfig {
  /// Engine identity of the config.
  pub path: String,
  pub error: LtxStructureParseError,
}
