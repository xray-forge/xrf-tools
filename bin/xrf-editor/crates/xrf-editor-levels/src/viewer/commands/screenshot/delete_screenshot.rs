use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::viewer::LevelViewerDirectory;

/// Delete a screenshot of the screenshots directory for good, with what stands beside it: a screenshot's report, a
/// level map's annotations.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "delete_screenshot")]
pub(crate) async fn levels_delete_screenshot(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  path: PathBuf,
) -> TauriResult {
  LevelViewerDirectory::require_screenshot(&directories, &path)?;

  execution
    .run_blocking("Deleting a screenshot", move || {
      fs::remove_file(&path).map_err(|error| format!("Failed to delete '{}': {error}", path.display()))?;

      for beside in [
        LevelViewerDirectory::get_report_path(&path),
        LevelViewerDirectory::get_annotations_path(&path),
      ] {
        match fs::remove_file(&beside) {
          Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(format!("Failed to delete '{}': {error}", beside.display()));
          }
          _ => {}
        }
      }

      Ok(())
    })
    .await?
}
