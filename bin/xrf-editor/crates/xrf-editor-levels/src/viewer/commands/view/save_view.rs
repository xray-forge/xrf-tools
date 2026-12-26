use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_fs::StagedFile;

use crate::viewer::LevelViewerDirectory;

/// Writes a level view's JSON text to the file `path`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_view")]
pub(crate) async fn levels_save_view(execution: State<'_, ExecutionState>, path: PathBuf, text: String) -> TauriResult {
  LevelViewerDirectory::require_view_file(&path)?;

  execution
    .run_blocking("Saving a level view", move || {
      StagedFile::write(&path, text.as_bytes())
        .map_err(|error| format!("Failed to write the view '{}': {error}", path.display()))
    })
    .await?
}
