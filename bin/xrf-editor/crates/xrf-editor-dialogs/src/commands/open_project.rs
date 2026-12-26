use std::sync::Arc;

use tauri::State;
use xrf_dialog::{DialogProject, DialogProjectDescriptor, DialogProjectLayout};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::SessionSnapshot;

use crate::project::{DialogProjects, OpenedDialogProject};
use crate::request::DialogsOpenRequest;

/// Opens a dialogs project, reading every dialog file and string table it holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_project")]
pub(crate) async fn dialogs_open_project(
  request: DialogsOpenRequest,
  projects: State<'_, DialogProjects>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Arc<DialogProjectDescriptor>>> {
  let DialogsOpenRequest {
    session_id,
    roots,
    mode,
    dialogs_prefix,
    translations_prefix,
  } = request;

  log::info!("Opening dialogs project: {} root(s), {:?}", roots.roots.len(), mode);

  let layout: DialogProjectLayout = DialogProjectLayout {
    dialogs_prefix,
    translations_prefix,
    ..DialogProjectLayout::new(mode)
  };
  let assets: AssetMountState = AssetMountState::clone(&assets);
  let opened: Arc<SessionSnapshot<OpenedDialogProject>> = projects
    .open_on_pool(&execution, session_id, "Opening a dialogs project", move || {
      // Every open reads the shared mounts afresh.
      let project: DialogProject = DialogProject::from_search(assets.search_fresh(&roots)?, &roots, &layout)?;

      Ok(OpenedDialogProject::new(project))
    })
    .await?;

  log::info!(
    "Opened {} dialog files, {} dialogs, {} findings, editable: {}",
    opened.descriptor.files.len(),
    opened.project.sum_dialogs(),
    opened.descriptor.findings.len(),
    opened.descriptor.is_editable
  );

  Ok(opened.map(OpenedDialogProject::describe))
}
