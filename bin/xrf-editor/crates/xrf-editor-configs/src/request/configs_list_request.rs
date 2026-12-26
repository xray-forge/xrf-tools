use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Request to list from one resolved root of an open project.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsListRequest {
  /// Open project to read; a closed one is refused.
  pub session_id: SessionId,
  /// Engine identity of the entry point to resolve.
  pub entry: String,
}
