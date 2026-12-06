use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::project::TranslationProjects;

/// Close the translations projects `session_ids` name, committed or opening; a closed one answers no read and takes no
/// save.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_project")]
pub(crate) fn translations_close_project(projects: State<'_, TranslationProjects>, session_ids: Vec<SessionId>) {
  projects.close(&session_ids);
}
