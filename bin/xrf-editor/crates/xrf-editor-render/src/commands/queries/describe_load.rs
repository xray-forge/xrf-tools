use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderLoadReport, RenderViewportId};

use crate::renderer::Renderer;

/// Say how far the level a viewport was last asked to show has loaded, for a caller polling rather than listening; none
/// before its view is made.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_load")]
pub(crate) async fn render_describe_load(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
) -> TauriResult<Option<RenderLoadReport>> {
  renderer.describe_load(viewport).await
}
