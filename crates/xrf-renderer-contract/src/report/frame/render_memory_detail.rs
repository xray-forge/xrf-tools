/// Detail of a requested memory report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderMemoryDetail {
  /// Totals only: wgpu's own counters and the GPU's memory figures, cheap enough to poll.
  Totals,
  /// Totals, the allocator's reserve and its allocations by name.
  ///
  /// The walk copies every allocation's name under the lock that creating or freeing a resource takes. That costs 0.3
  /// ms of a frame at a level's few thousand allocations, so request it only while the sections are shown.
  Sections,
}
