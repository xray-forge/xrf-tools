use serde::Serialize;
use xrf_renderer_contract::{RenderMemoryReport, RenderMemorySection};

/// Renderer's GPU memory for agents, from [`RenderMemoryReport`].
///
/// A figure is null when the backend or driver does not report it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameGpuMemoryReading<'a> {
  /// Dedicated memory of the GPU.
  pub(crate) total_bytes: Option<u64>,
  /// Part of it the system currently lets this process use.
  pub(crate) budget_bytes: Option<u64>,
  /// Memory the process uses there, of every kind.
  pub(crate) used_bytes: Option<u64>,
  /// Memory allocated for the renderer's resources.
  pub(crate) allocated_bytes: Option<u64>,
  /// Memory the allocator reserved in its blocks.
  pub(crate) reserved_bytes: Option<u64>,
  /// Highest allocated memory since the renderer started.
  pub(crate) peak_allocated_bytes: Option<u64>,
  /// Allocated memory by resource name, largest first, each with its `bytes` and `count`.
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
