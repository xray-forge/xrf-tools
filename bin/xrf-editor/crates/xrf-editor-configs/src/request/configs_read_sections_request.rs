use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Request to read sections of a resolved root.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsReadSectionsRequest {
  /// Open project to read; a closed one is refused.
  pub session_id: SessionId,
  /// Engine identity of the entry point the sections belong to.
  pub entry: String,
  /// Sections to read, named as in the index.
  pub names: Vec<String>,
}
