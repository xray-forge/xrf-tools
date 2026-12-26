use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;
use xrf_translation::TranslationProjectMode;
use xrf_vfs::XrayRoots;

/// Request to open a translation project under a session id the page chose.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationsOpenRequest {
  pub session_id: SessionId,
  pub roots: XrayRoots,
  pub mode: TranslationProjectMode,
  pub prefix: Option<String>,
}
