use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::project::ExportsProjects;

/// Close the exports projects `session_ids` name, committed or opening; a closed one answers no read.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_project")]
pub(crate) fn exports_close_project(projects: State<'_, ExportsProjects>, session_ids: Vec<SessionId>) {
  projects.close(&session_ids);
}
