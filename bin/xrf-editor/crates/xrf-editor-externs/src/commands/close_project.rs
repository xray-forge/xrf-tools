use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::project::ExternsProjects;

/// Closes the externs projects of `session_ids`, opened or still opening.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_project")]
pub(crate) fn externs_close_project(projects: State<'_, ExternsProjects>, session_ids: Vec<SessionId>) {
  projects.close(&session_ids);
}
