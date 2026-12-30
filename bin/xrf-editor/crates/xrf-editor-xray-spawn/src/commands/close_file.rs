use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::file::SpawnFiles;

/// Closes the spawns of `session_ids`, opened or still opening.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_file")]
pub(crate) fn xray_spawn_close_file(files: State<'_, SpawnFiles>, session_ids: Vec<SessionId>) {
  files.close(&session_ids);
}
