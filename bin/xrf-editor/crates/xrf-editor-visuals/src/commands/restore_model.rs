use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;

use crate::model::{SelectedVisual, SelectedVisualDescription, VisualModels};

/// Returns the newest model `tool` opened in the calling window, under its original session.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_model")]
pub(crate) async fn visuals_restore_model(
  models: State<'_, VisualModels>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<Arc<SelectedVisualDescription>>> {
  Ok(
    models
      .restore_as(&SessionScope::of(&window, tool), SelectedVisual::describe)
      .into(),
  )
}
