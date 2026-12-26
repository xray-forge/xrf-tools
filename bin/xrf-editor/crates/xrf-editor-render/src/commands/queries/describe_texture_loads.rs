use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderTextureReport, RenderViewportId};

use crate::renderer::Renderer;

/// Returns the load result of every texture a viewport's level samples.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_texture_loads")]
pub(crate) async fn render_describe_texture_loads(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
) -> TauriResult<Vec<RenderTextureReport>> {
  renderer.describe_texture_loads(viewport).await
}
