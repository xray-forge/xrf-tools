use serde::{Deserialize, Serialize};
use xrf_vfs::XrayRoots;

/// Request to format configs or check their format.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsFormatRequest {
  /// Trees to search, each with its mount mode.
  pub roots: XrayRoots,
  /// Scope inside those trees, or null for all of them.
  pub prefix: Option<String>,
}
