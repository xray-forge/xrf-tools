use serde::Serialize;
use xrf_editor_core::session::SessionId;

/// A texture document opened, named as the page names it from then on.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureDocumentOpened {
  pub session_id: SessionId,
}
