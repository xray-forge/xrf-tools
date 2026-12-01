use serde::Serialize;
use xrf_renderer::RenderFrameReport;

use crate::memory::game_process_memory::GameProcessMemory;

/// What the readout's memory line says, as an agent reads it in the status: the bytes the process has committed of its
/// own memory and those of them resident (its private working set), what it holds of the GPU's own memory and what the
/// system lets it hold there, as the driver tells both, and what the renderer's allocator holds. Each is null where it
/// was not read, or before the first frame report for the GPU's.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameMemoryReading {
  /// The process's private commit.
  pub committed_bytes: Option<u64>,
  /// The process's private working set: what of its own is resident now.
  pub working_set_bytes: Option<u64>,
  /// What the process holds of the GPU's own memory.
  pub gpu_used_bytes: Option<u64>,
  /// What the system lets the process hold there.
  pub gpu_budget_bytes: Option<u64>,
  /// What the renderer's allocator holds.
  pub renderer_allocated_bytes: Option<u64>,
}

impl GameMemoryReading {
  /// The reading of `process`'s memory as last read and of `report`, the latest frame report.
  pub(crate) fn of(process: Option<GameProcessMemory>, report: Option<&RenderFrameReport>) -> Self {
    Self {
      committed_bytes: process.map(|process| process.committed),
      working_set_bytes: process.and_then(|process| process.working_set),
      gpu_used_bytes: report.and_then(|report| report.memory.used),
      gpu_budget_bytes: report.and_then(|report| report.memory.budget),
      renderer_allocated_bytes: report.and_then(|report| report.memory.allocated),
    }
  }
}
