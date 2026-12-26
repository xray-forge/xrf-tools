use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_vfs::XrayLogicalPath;

use crate::project::{ConfigsDocument, ConfigsProjects};
use crate::request::ConfigsReadDocumentRequest;

/// Reads one config for the authored view: its lines, structure and own findings.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_document")]
pub(crate) async fn configs_read_document(
  execution: State<'_, ExecutionState>,
  projects: State<'_, ConfigsProjects>,
  request: ConfigsReadDocumentRequest,
) -> TauriResult<SessionSnapshot<ConfigsDocument>> {
  let ConfigsReadDocumentRequest { session_id, path } = request;
  let path: XrayLogicalPath = XrayLogicalPath::new(&path)?;

  // The cost is bounded by the include tree of the config's entry point, on a game tree `system.ltx` with most configs
  // under it. A project closed during the read still gets its answer, which is safe because reading commits nothing.
  projects
    .read_on_pool(&execution, session_id, "Configs document read", move |opened| {
      opened.read_document(&path)
    })
    .await
}
