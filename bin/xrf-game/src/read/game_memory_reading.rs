use serde::Serialize;
use xrf_renderer::RenderFrameReport;

use crate::memory::game_process_memory::GameProcessMemory;

/// Readout memory line as agents read it in the status, in bytes. Each value is null where it was not read, and the GPU
/// values are null before the first frame report.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameMemoryReading {
  /// Private commit of the process.
  pub committed_bytes: Option<u64>,
  /// Private working set of the process, resident now.
  pub working_set_bytes: Option<u64>,
  /// GPU memory held by the process.
  pub gpu_used_bytes: Option<u64>,
  /// GPU memory budget the system grants the process.
  pub gpu_budget_bytes: Option<u64>,
  /// Bytes held by the renderer allocator.
  pub renderer_allocated_bytes: Option<u64>,
  /// Resources the renderer allocator holds allocated, textures and buffers of every viewport, so one a level leaves
  /// behind shows as a count that does not come back down.
  pub renderer_allocations: Option<u32>,
}

impl GameMemoryReading {
  /// Creates the reading of the last process memory read and the latest frame `report`.
  pub(crate) fn of(process: Option<GameProcessMemory>, report: Option<&RenderFrameReport>) -> Self {
    Self {
      committed_bytes: process.map(|process| process.committed),
      working_set_bytes: process.and_then(|process| process.working_set),
      gpu_used_bytes: report.and_then(|report| report.memory.used),
      gpu_budget_bytes: report.and_then(|report| report.memory.budget),
      renderer_allocated_bytes: report.and_then(|report| report.memory.allocated),
      // The sections hold every allocation, those past the listed ones summed into the last.
      renderer_allocations: report
        .filter(|report| report.memory.allocated.is_some())
        .map(|report| report.memory.sections.iter().map(|section| section.count).sum()),
    }
  }
}
