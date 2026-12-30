use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::file::{SpawnChunk, SpawnChunkKind, SpawnFiles};

/// Returns a copy of one large chunk of the spawn `session_id` holds.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_chunk")]
pub(crate) async fn xray_spawn_read_chunk(
  session_id: SessionId,
  chunk: SpawnChunkKind,
  files: State<'_, SpawnFiles>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<SpawnChunk>> {
  files
    .read_on_pool(&execution, session_id, "Reading a spawn chunk", move |opened| {
      Ok(opened.read_chunk(chunk))
    })
    .await
}
