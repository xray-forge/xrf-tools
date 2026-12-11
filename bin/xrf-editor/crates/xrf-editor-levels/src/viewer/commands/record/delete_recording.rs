use std::fs;
use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::viewer::LevelViewerDirectory;

/// Permanently delete a video from the recordings directory.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "delete_recording")]
pub(crate) async fn levels_delete_recording(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  path: PathBuf,
) -> TauriResult {
  LevelViewerDirectory::require_recording(&directories, &path)?;

  execution
    .run_blocking("Deleting a recording", move || {
      fs::remove_file(&path).map_err(|error| format!("Failed to delete '{}': {error}", path.display()))
    })
    .await?
}
