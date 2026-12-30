use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;

use crate::file::{SpawnFiles, SpawnSession, SpawnSessionDescriptor};

/// Returns the newest spawn `tool` opened in the calling window, described without its large chunks.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_file")]
pub(crate) async fn xray_spawn_restore_file(
  files: State<'_, SpawnFiles>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<SpawnSessionDescriptor>> {
  Ok(
    files
      .restore_as(&SessionScope::of(&window, tool), SpawnSession::describe)
      .into(),
  )
}
