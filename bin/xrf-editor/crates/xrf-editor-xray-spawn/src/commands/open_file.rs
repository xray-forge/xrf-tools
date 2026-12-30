use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::file::{SpawnFiles, SpawnSession, SpawnSessionDescriptor};

/// Opens the packed spawn at `path` and returns its description without the large chunks.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_file")]
pub(crate) async fn xray_spawn_open_file(
  session_id: SessionId,
  path: PathBuf,
  files: State<'_, SpawnFiles>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<SpawnSessionDescriptor>> {
  log::info!("Opening spawn '{}'", path.display());

  let opened = files
    .open_on_pool(&execution, session_id, "Opening a spawn", move || {
      SpawnSession::read(path)
    })
    .await?;

  Ok(opened.map(SpawnSession::describe))
}
