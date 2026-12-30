use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_ltx_inspect::LtxSectionSchemaReport;
use xrf_vfs::XrayLogicalPath;

use crate::project::ConfigsProjects;
use crate::request::ConfigsReadSectionSchemaRequest;

/// Returns the schema of one section and how the section measures against it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_section_schema")]
pub(crate) async fn configs_read_section_schema(
  execution: State<'_, ExecutionState>,
  projects: State<'_, ConfigsProjects>,
  request: ConfigsReadSectionSchemaRequest,
) -> TauriResult<SessionSnapshot<Option<LtxSectionSchemaReport>>> {
  let ConfigsReadSectionSchemaRequest {
    session_id,
    entry,
    section,
  } = request;

  let entry: XrayLogicalPath = XrayLogicalPath::new(&entry)?;

  projects
    .read_on_pool(&execution, session_id, "Configs section schema", move |opened| {
      opened.with_reader(&entry, |reader, _| Ok(reader.read_section_schema(&section)))
    })
    .await
}
