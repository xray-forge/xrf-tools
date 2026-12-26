use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::level::SelectedLevels;

/// Closes each level named in `session_ids` once, unbinding it from its scope.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_level")]
pub(crate) fn levels_close_level(levels: State<'_, SelectedLevels>, session_ids: Vec<SessionId>) {
  levels.close(&session_ids);
}
