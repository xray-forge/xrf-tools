use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::{CaptureFile, Renderer};

use crate::viewer::{LevelViewerDirectory, ScreenshotSaveRequest};

/// Writes a viewport's next finished frame, at its drawn size, to a PNG of the screenshots directory.
///
/// Overlays and the selection outline are left out; the level objects' helpers are drawn on request.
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
