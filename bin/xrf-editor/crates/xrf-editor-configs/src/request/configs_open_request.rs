use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;
use xrf_vfs::XrayRoots;

/// Request to open a configs project.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsOpenRequest {
  pub session_id: SessionId,
  /// Trees to search, each with its mount mode.
  pub roots: XrayRoots,
  /// Scope inside those trees, or null for all of them.
  pub prefix: Option<String>,
  /// Whether to resolve configs with the DLTX patch dialect.
  pub is_dltx: bool,
}
