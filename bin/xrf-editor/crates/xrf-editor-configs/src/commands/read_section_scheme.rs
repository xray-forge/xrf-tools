use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_ltx_inspect::LtxSectionSchemeReport;
use xrf_utils::error_to_string;
use xrf_vfs::XrayLogicalPath;

use crate::project::ConfigsProjects;
use crate::request::ConfigsReadSectionSchemeRequest;

/// What one section is judged by, and how it measures against that.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_section_scheme")]
pub(crate) async fn configs_read_section_scheme(
  execution: State<'_, ExecutionState>,
  projects: State<'_, ConfigsProjects>,
  request: ConfigsReadSectionSchemeRequest,
) -> TauriResult<SessionSnapshot<Option<LtxSectionSchemeReport>>> {
  let ConfigsReadSectionSchemeRequest {
    session_id,
    entry,
    section,
  } = request;

  let entry: XrayLogicalPath = XrayLogicalPath::new(&entry).map_err(error_to_string)?;

  projects
    .read_on_pool(&execution, session_id, "Configs section scheme", move |opened| {
      opened.with_reader(&entry, |reader, _| Ok(reader.read_section_scheme(&section)))
    })
    .await
}
