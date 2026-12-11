use std::fs;
use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_fs::StagedFile;

use crate::viewer::LevelViewerDirectory;

/// Copy a screenshot of the screenshots directory to where the page names, as Save as does; read whole first, so a
/// failed copy leaves no partial file and keeps any file it would have replaced.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "copy_screenshot")]
pub(crate) async fn levels_copy_screenshot(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  path: PathBuf,
  target: PathBuf,
) -> TauriResult {
  LevelViewerDirectory::require_screenshot(&directories, &path)?;

  execution
    .run_blocking("Copying a screenshot", move || {
      let bytes: Vec<u8> = fs::read(&path).map_err(|error| format!("Failed to read '{}': {error}", path.display()))?;

      StagedFile::write(&target, &bytes)
        .map_err(|error| format!("Failed to copy '{}' to '{}': {error}", path.display(), target.display()))
    })
    .await?
}
