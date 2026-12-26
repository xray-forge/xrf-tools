use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::viewer::LevelViewerDirectory;

/// Returns the default directory for exporting and importing views, creating it when missing.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_view_directory")]
pub(crate) async fn levels_get_view_directory(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<String> {
  let directory: PathBuf = LevelViewerDirectory::Views.get_path(&directories)?;

  execution
    .run_blocking("Making the views folder", move || {
      LevelViewerDirectory::make(directory).map(|directory: PathBuf| directory.display().to_string())
    })
    .await?
}
