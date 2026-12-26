use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::project::TranslationProjects;

/// Closes the translation projects of `session_ids`, open or still opening; a closed one refuses reads and saves.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_project")]
pub(crate) fn translations_close_project(projects: State<'_, TranslationProjects>, session_ids: Vec<SessionId>) {
  projects.close(&session_ids);
}
