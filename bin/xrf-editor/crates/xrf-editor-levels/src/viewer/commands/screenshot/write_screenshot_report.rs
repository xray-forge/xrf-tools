use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_fs::StagedFile;

use crate::viewer::LevelViewerDirectory;

/// Write a screenshot's report beside it in the screenshots directory, as its JSON text; answers where it was written.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "write_screenshot_report")]
pub(crate) async fn levels_write_screenshot_report(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  path: PathBuf,
  text: String,
) -> TauriResult<String> {
  LevelViewerDirectory::require_screenshot(&directories, &path)?;

  let report: PathBuf = LevelViewerDirectory::get_report_path(&path);

  execution
    .run_blocking("Writing a screenshot's report", move || {
      StagedFile::write(&report, text.as_bytes())
        .map(|()| report.display().to_string())
        .map_err(|error| format!("Failed to write the report '{}': {error}", report.display()))
    })
    .await?
}
