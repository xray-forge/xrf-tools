use std::sync::mpsc::Receiver;
use std::time::Duration;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_render::{RenderAnswer, Renderer};
use xrf_renderer_contract::{RenderMemoryDetail, RenderMemoryReport};

use crate::diagnostics::memory::{GpuMemoryUsage, MemoryUsage, WebviewProcess, WebviewProcessProbe};

/// Longest wait for the render thread's GPU reading, which it takes between two frames.
const GPU_ANSWER_TIMEOUT: Duration = Duration::from_millis(500);

/// Returns the memory of the application, its webview processes and the GPU, or null on a platform other than Windows.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_memory_usage")]
pub(crate) async fn system_get_memory_usage(
  probe: State<'_, WebviewProcessProbe>,
  renderer: State<'_, Renderer>,
) -> TauriResult<Option<MemoryUsage>> {
  // Requested first, so the render thread answers while the webview's processes are listed. Only totals are requested,
  // because a poll must not walk every allocation.
  let answer: Receiver<Option<RenderMemoryReport>> = renderer.describe_memory(RenderMemoryDetail::Totals);
  let processes: Vec<WebviewProcess> = probe.list().await?;
  // A missing render thread and one busy past the timeout both count as no GPU reading.
  let report: Option<RenderMemoryReport> =
    RenderAnswer::await_answer(answer, GPU_ANSWER_TIMEOUT, String::from("The renderer's GPU memory"))
      .await
      .ok()
      .flatten();

  Ok(MemoryUsage::read(
    std::process::id(),
    &processes,
    report.as_ref().map(GpuMemoryUsage::from),
  ))
}
