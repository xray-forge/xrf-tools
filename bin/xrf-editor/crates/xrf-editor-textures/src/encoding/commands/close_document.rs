use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::encoding::TextureDocuments;

/// Close the documents `session_ids` name, letting the pixels and encodes they keep go.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_document")]
pub(crate) fn textures_close_document(documents: State<'_, TextureDocuments>, session_ids: Vec<SessionId>) {
  documents.close(&session_ids);
}
