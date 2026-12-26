use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderMemoryDetail, RenderMemoryReport};

use crate::renderer::{RenderAnswer, Renderer};

/// Returns the renderer's GPU memory with its allocator's reserve and named allocations; fails while no renderer runs.
///
/// Null while the renderer runs without a GPU. Walking the allocator adds 0.3 ms to the frame it runs in, so frame
/// reports carry only the totals.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_memory")]
pub(crate) async fn render_describe_memory(renderer: State<'_, Renderer>) -> TauriResult<Option<RenderMemoryReport>> {
  RenderAnswer::await_answer(
    renderer.describe_memory(RenderMemoryDetail::Sections),
    RenderAnswer::TIMEOUT,
    String::from("The renderer answered no GPU memory"),
  )
  .await
}
