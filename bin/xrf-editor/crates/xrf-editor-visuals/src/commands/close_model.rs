use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::model::VisualModels;

/// Close the models `session_ids` name, committed or opening; a closed one answers no read.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_model")]
pub(crate) fn visuals_close_model(models: State<'_, VisualModels>, session_ids: Vec<SessionId>) {
  models.close(&session_ids);
}
