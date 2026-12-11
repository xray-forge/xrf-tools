use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::{CaptureFile, Renderer};

use crate::viewer::{LevelViewerDirectory, ScreenshotSaveRequest};

/// Write a viewport's next finished frame to a PNG file of the level viewer's screenshots directory: the whole viewport
/// at its drawn size, without its overlays or its selection's outline, its level objects' helpers over it where asked.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_screenshot")]
pub(crate) async fn levels_save_screenshot(
  renderer: State<'_, Renderer>,
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  request: ScreenshotSaveRequest,
) -> TauriResult {
  let ScreenshotSaveRequest {
    viewport,
    path,
    screenshot,
  } = request;

  LevelViewerDirectory::require_screenshot(&directories, &path)?;

  CaptureFile::save(
    &execution,
    renderer.screenshot_viewport(viewport, screenshot),
    path,
    format!("Viewport {viewport} drew no frame to take a screenshot of"),
  )
  .await
}
