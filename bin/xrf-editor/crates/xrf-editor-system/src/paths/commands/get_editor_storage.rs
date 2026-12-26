use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::paths::EditorStorageUsage;

/// Measures the files in the application's data directory, by kind.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_editor_storage")]
pub(crate) async fn system_get_editor_storage(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<EditorStorageUsage> {
  let root: PathBuf = directories
    .get_app_data_directories()
    .into_iter()
    .next()
    .ok_or_else(|| String::from("The application has no data directory"))?;

  // On the pool, because every file is measured.
  execution
    .run_blocking("Measuring the application's storage", move || {
      EditorStorageUsage::measure(&root)
    })
    .await
}
