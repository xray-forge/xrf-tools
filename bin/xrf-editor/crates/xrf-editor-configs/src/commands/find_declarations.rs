use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_ltx_inspect::LtxDeclarationQuery;

use crate::project::{ConfigsDeclarationSearch, ConfigsProjects};
use crate::request::ConfigsFindDeclarationsRequest;

/// Where the open project writes a section, a field or a value: declarations and patches alike, archived configs too.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "find_declarations")]
pub(crate) async fn configs_find_declarations(
  execution: State<'_, ExecutionState>,
  projects: State<'_, ConfigsProjects>,
  request: ConfigsFindDeclarationsRequest,
) -> TauriResult<SessionSnapshot<ConfigsDeclarationSearch>> {
  let query: LtxDeclarationQuery = request
    .get_query()
    .ok_or_else(|| String::from("Cannot find declarations without a section, a field or a value to look for"))?;

  projects
    .read_on_pool(&execution, request.session_id, "Configs declarations", move |opened| {
      opened.find_declarations(query)
    })
    .await
}
