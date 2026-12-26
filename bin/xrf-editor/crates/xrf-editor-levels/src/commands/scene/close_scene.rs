use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::scene::SelectedScenes;

/// Closes each scene named in `session_ids` once, unbinding it from its scope.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_scene")]
pub(crate) fn levels_close_scene(scenes: State<'_, SelectedScenes>, session_ids: Vec<SessionId>) {
  scenes.close(&session_ids);
}
