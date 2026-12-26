use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;

use crate::paths::PathDescription;

/// Describes a path: missing, a file, or a directory with its number of entries.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_path")]
pub(crate) async fn system_describe_path(
  execution: State<'_, ExecutionState>,
  path: PathBuf,
) -> TauriResult<PathDescription> {
  // On the pool, because counting a directory's entries takes longer the more it has.
  execution
    .run_blocking("Describing a path", move || {
      PathDescription::read(&path).map_err(|error| format!("Could not read {}: {error}", path.display()))
    })
    .await?
}
