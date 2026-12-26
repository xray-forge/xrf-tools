use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;

use crate::encoding::{TextureContent, TextureDocuments};

/// Releases the document's stored pixels that none of `contents` uses.
///
/// `contents` lists every content the page can still reach through its undo steps, its edits and the files.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "retain_contents")]
pub(crate) fn textures_retain_contents(
  documents: State<'_, TextureDocuments>,
  document_id: SessionId,
  contents: Vec<TextureContent>,
) -> TauriResult<()> {
  documents.require(document_id)?.retain(&contents);

  Ok(())
}
