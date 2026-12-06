use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::viewer::LevelViewerFolder;

/// The folder the level viewer's views are exported to and imported from by default, made where it is not yet.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_view_folder")]
pub(crate) async fn levels_get_view_folder(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<String> {
  let folder: PathBuf = LevelViewerFolder::Views.get_path(&directories)?;

  execution
    .run_blocking("Making the views folder", move || {
      LevelViewerFolder::make(folder).map(|folder: PathBuf| folder.display().to_string())
    })
    .await?
}
