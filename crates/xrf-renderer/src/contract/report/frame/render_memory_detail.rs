/// How much a memory report asked of the renderer reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderMemoryDetail {
  /// The totals wgpu keeps as resources are made and freed, and what the GPU's own memory holds and allows: a few
  /// reads, cheap enough for a poll.
  Totals,
  /// The totals, and the allocator walked for its reserve and its allocations by name. The walk copies every
  /// allocation's name under the lock every resource made or freed takes, a third of a millisecond of the frame it runs
  /// in at a level's few thousand, so it is for a view showing the sections while it shows them.
  Sections,
}
