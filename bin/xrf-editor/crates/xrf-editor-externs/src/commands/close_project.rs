use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::project::ExternsProjects;

/// Close the externs projects `session_ids` name, committed or opening; a closed one answers no read.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_project")]
pub(crate) fn externs_close_project(projects: State<'_, ExternsProjects>, session_ids: Vec<SessionId>) {
  projects.close(&session_ids);
}
