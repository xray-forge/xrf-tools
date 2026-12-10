use std::sync::mpsc::Receiver;

use xrf_renderer_contract::RenderMemoryReport;

/// What the renderer holds on the GPU, walked through every allocation for its reserve and its sections by name: the
/// renderer, or a test double. Frame reports carry only the totals, as walking costs the frame it runs in a third of a
/// millisecond, so a reader of the sections asks here, and only while it shows them. Asking never waits; the answer
/// arrives once the render thread takes the ask, none while no GPU runs.
pub(crate) trait GameMemoryView {
  /// Asks what the renderer holds on the GPU, its allocator walked.
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>>;
}
