use std::path::PathBuf;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_renderer_contract::RenderViewportId;

use crate::capture::CaptureFile;
use crate::renderer::Renderer;

/// Write a viewport's next presented frame to a PNG file, as the renderer drew it rather than as the screen shows it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_capture")]
pub(crate) async fn render_save_capture(
  renderer: State<'_, Renderer>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
  path: PathBuf,
) -> TauriResult {
  CaptureFile::save(
    &execution,
    renderer.capture_viewport(viewport),
    path,
    format!("Viewport {viewport} drew no frame to capture"),
  )
  .await
}
