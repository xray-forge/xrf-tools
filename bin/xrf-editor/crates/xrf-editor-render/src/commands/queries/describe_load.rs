use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderLoadReport, RenderViewportId};

use crate::renderer::Renderer;

/// Returns the load progress of the level a viewport was last asked to show, for polling; null before its view is made.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_load")]
pub(crate) async fn render_describe_load(
  renderer: State<'_, Renderer>,
  viewport: RenderViewportId,
) -> TauriResult<Option<RenderLoadReport>> {
  renderer.describe_load(viewport).await
}
