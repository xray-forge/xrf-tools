use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderLevelHit, RenderViewportId};

use crate::renderer::{RenderPickRequest, Renderer};

/// Returns what a viewport's level draws under a point, or null; glass counts as a hit unless the request skips it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "pick")]
pub(crate) async fn render_pick(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
  request: RenderPickRequest,
) -> TauriResult<Option<RenderLevelHit>> {
  renderer.pick(viewport, request).await
}
