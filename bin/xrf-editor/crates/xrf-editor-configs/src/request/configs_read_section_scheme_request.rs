use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Request to judge one section of a resolved root by its scheme.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConfigsReadSectionSchemeRequest {
  /// Open project to read; a closed one is refused.
  pub session_id: SessionId,
  /// Engine identity of the entry point the section belongs to.
  pub entry: String,
  /// Section to judge, named as in the index.
  pub section: String,
}
