use std::sync::mpsc::Receiver;

use xrf_renderer_contract::RenderMemoryReport;

/// View that reports the renderer's GPU memory by section: the renderer, or a test double.
///
/// Frame reports carry only the totals, since walking every allocation costs its frame 0.3 ms. Call it only while the
/// sections show.
pub trait GameMemoryView {
  /// Requests the report without waiting. The render thread answers it, with `None` while no GPU runs.
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>>;
}
