use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::model::VisualModels;

/// Closes the models of `session_ids`, open or still opening; a closed one refuses reads.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_model")]
pub(crate) fn visuals_close_model(models: State<'_, VisualModels>, session_ids: Vec<SessionId>) {
  models.close(&session_ids);
}
