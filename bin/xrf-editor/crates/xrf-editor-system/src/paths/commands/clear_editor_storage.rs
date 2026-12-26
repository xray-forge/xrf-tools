use std::io;
use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::paths::EditorStorageKind;

/// Deletes the application's files of a kind it can rebuild. Only the renderer's cache is one; other kinds are refused.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "clear_editor_storage")]
pub(crate) async fn system_clear_editor_storage(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  kind: EditorStorageKind,
) -> TauriResult<()> {
  let directory: PathBuf = kind
    .get_clearable_directory()
    .ok_or_else(|| format!("{kind:?} cannot be cleared"))?;
  let path: PathBuf = directories
    .get_app_data_directories()
    .into_iter()
    .next()
    .ok_or_else(|| String::from("The application has no data directory"))?
    .join(directory);

  execution
    .run_blocking(
      "Clearing the application's storage",
      move || match xrf_fs::remove_dir_all(&path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
          Err(format!("Could not clear {}: {error}", path.display()))
        }
        _ => {
          log::info!("Cleared {}", path.display());

          Ok(())
        }
      },
    )
    .await?
}
