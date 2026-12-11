use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::viewer::LevelViewerDirectory;

/// The first free path for a screenshot named `name` in the screenshots directory, `-2`, `-3` and on added for one
/// taken within the same second.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "find_screenshot_path")]
pub(crate) async fn levels_find_screenshot_path(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  name: String,
) -> TauriResult<String> {
  let directory: PathBuf = LevelViewerDirectory::Screenshots.get_path(&directories)?;

  execution
    .run_blocking("Finding a screenshot's path", move || {
      LevelViewerDirectory::find_free_screenshot(&LevelViewerDirectory::make(directory)?, &name)
        .map(|path: PathBuf| path.display().to_string())
    })
    .await?
}
