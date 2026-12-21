use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;

use crate::encoding::{TextureContent, TextureDocuments};

/// Tell a document which of its contents the page still reaches, through its steps, its edits and what the files say,
/// letting go of the pixels kept for readings none of them is made of.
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
