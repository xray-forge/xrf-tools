use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderFrameReport, RenderViewportId};

use crate::renderer::Renderer;

/// Say what a viewport's frames cost when it last reported them, as its `Frame` events do, for a caller polling rather
/// than listening; none before its first report.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_frame")]
pub(crate) async fn render_describe_frame(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
) -> TauriResult<Option<RenderFrameReport>> {
  renderer.describe_frame(viewport).await
}
