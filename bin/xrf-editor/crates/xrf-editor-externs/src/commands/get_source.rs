use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;
use xrf_externs::ExternSourceContent;

use crate::project::ExternsProjects;

/// Read the source the extern `name` is declared in, from the project `session_id` holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_source")]
pub(crate) async fn externs_get_source(
  session_id: SessionId,
  name: &str,
  projects: State<'_, ExternsProjects>,
) -> TauriResult<ExternSourceContent> {
  log::info!("Reading source of xr export: {name}");

  projects
    .require(session_id)?
    .read_declaration_source(name)
    .map_err(String::from)
}
