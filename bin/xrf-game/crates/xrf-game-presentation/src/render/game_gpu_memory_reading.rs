use serde::Serialize;
use xrf_renderer_contract::{RenderMemoryReport, RenderMemorySection};

/// What the renderer holds on the GPU as agents read it, every figure named in bytes, as [`RenderMemoryReport`] keeps
/// it. Each figure is null where the backend or driver says nothing.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameGpuMemoryReading<'a> {
  /// The GPU's own memory.
  pub(crate) total_bytes: Option<u64>,
  /// Of it, what the system lets this process hold now.
  pub(crate) budget_bytes: Option<u64>,
  /// What the process holds there, everything counted.
  pub(crate) used_bytes: Option<u64>,
  /// What the GPU allocator holds allocated for everything the renderer made.
  pub(crate) allocated_bytes: Option<u64>,
  /// What it reserved in its blocks.
  pub(crate) reserved_bytes: Option<u64>,
  /// The most it held allocated since the renderer started.
  pub(crate) peak_allocated_bytes: Option<u64>,
  /// What it holds allocated by the names the resources were made under, the largest first, each with its `bytes` and
  /// `count`.
  pub(crate) sections: &'a [RenderMemorySection],
}

impl<'a> GameGpuMemoryReading<'a> {
  /// Creates the reading of `memory`.
  pub fn of(memory: &'a RenderMemoryReport) -> Self {
    Self {
      total_bytes: memory.total,
      budget_bytes: memory.budget,
      used_bytes: memory.used,
      allocated_bytes: memory.allocated,
      reserved_bytes: memory.reserved,
      peak_allocated_bytes: memory.peak_allocated,
      sections: &memory.sections,
    }
  }
}
