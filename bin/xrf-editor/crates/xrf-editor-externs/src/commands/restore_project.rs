use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;
use xrf_externs::ExternsProject;

use crate::project::ExternsProjects;

/// Returns the newest externs project `tool` opened in the calling window, so a reloaded page can attach to it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_project")]
pub(crate) async fn externs_restore_project(
  projects: State<'_, ExternsProjects>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<ExternsProject>> {
  Ok(projects.restore(&SessionScope::of(&window, tool)).into())
}
