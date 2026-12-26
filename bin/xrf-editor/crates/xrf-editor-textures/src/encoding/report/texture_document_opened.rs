use serde::Serialize;
use xrf_editor_core::session::SessionId;

/// Session id of an opened texture document.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureDocumentOpened {
  pub session_id: SessionId,
}
