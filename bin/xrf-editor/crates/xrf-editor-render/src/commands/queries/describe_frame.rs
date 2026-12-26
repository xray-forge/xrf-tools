use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderFrameReport, RenderViewportId};

use crate::renderer::Renderer;

/// Returns the frame costs a viewport last reported in a `Frame` event, for polling; null before its first report.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_frame")]
pub(crate) async fn render_describe_frame(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
) -> TauriResult<Option<RenderFrameReport>> {
  renderer.describe_frame(viewport).await
}
