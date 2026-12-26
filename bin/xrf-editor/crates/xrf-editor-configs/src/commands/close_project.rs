use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::project::ConfigsProjects;

/// Closes the configs projects of `session_ids`, open or still opening, and drops what they resolved.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_project")]
pub(crate) fn configs_close_project(projects: State<'_, ConfigsProjects>, session_ids: Vec<SessionId>) {
  projects.close(&session_ids);
}
