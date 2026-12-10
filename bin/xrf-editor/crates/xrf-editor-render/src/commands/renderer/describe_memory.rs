use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_renderer_contract::{RenderMemoryDetail, RenderMemoryReport};

use crate::renderer::{RenderAnswer, Renderer};

/// Say what the renderer holds on the GPU with its allocator walked for its reserve and its allocations by name, for a
/// view showing them while it shows them: the walk costs the frame it runs in a third of a millisecond, so frame
/// reports carry the totals alone. None while the renderer runs no GPU.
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
