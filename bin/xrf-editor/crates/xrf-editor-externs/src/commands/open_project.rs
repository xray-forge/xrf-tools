use std::path::Path;
use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_externs::ExternsProject;

use crate::project::ExternsProjects;

/// Open the scripts project at `project_path` and parse every extern it declares, answering the whole project, which
/// the page lists in full.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_project")]
pub(crate) async fn externs_open_project(
  session_id: SessionId,
  project_path: String,
  projects: State<'_, ExternsProjects>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<Arc<SessionSnapshot<ExternsProject>>> {
  log::info!("Parsing externs from project: {project_path}");

  projects
    .open_on_pool(&execution, session_id, "Opening an exports project", move || {
      ExternsProject::open(Path::new(&project_path)).map_err(String::from)
    })
    .await
}
