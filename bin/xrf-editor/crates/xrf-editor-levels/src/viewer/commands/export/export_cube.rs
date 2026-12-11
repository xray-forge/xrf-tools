use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;

use crate::viewer::export::cube::{CubeExportRequest, CubeExporter};
use crate::viewer::{LevelViewerDirectory, LevelViewerReport};

/// Write a cubemap of the screenshots directory again as a cube DDS, six TGAs or six PNGs; answers the files written.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "export_cube")]
pub(crate) async fn levels_export_cube(
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  request: CubeExportRequest,
) -> TauriResult<Vec<PathBuf>> {
  LevelViewerDirectory::require_screenshot(&directories, &request.path)?;
  LevelViewerReport::exporting_cube(&request.path, &request.target);

  execution
    .run_blocking("Exporting a cubemap", move || CubeExporter::export(&request))
    .await?
}
