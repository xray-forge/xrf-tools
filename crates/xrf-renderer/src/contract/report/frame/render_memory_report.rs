use serde::{Deserialize, Serialize};

use crate::context::gpu_memory_budget::GpuMemoryBudget;
use crate::contract::report::frame::render_memory_section::RenderMemorySection;
use crate::frame::readback::gpu_memory::GpuMemory;

/// What the renderer holds on the GPU, and what the GPU's own memory holds and allows.
///
/// A frame report carries the totals alone; the reserve and the sections, which walk every allocation, come only in a
/// memory report asked for with its sections.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderMemoryReport {
  /// Bytes of the GPU's own memory, of it what the system lets this process hold now, and what the process holds there,
  /// everything counted (DLSS's and the driver's with the renderer's); none where the backend or driver says nothing.
  pub total: Option<u64>,
  pub budget: Option<u64>,
  pub used: Option<u64>,
  /// Bytes allocated for everything the renderer made, textures, buffers and targets of every viewport; none where the
  /// backend counts none.
  pub allocated: Option<u64>,
  /// Buffers and textures the renderer holds, so one a level leaves behind shows as a count that does not come back
  /// down; none where the backend counts none.
  pub resources: Option<u64>,
  /// Bytes the GPU allocator reserved in its blocks; none in a frame report and where the backend reports none.
  pub reserved: Option<u64>,
  /// The most allocated at any report or ask since the renderer started; none where the backend counts none.
  pub peak_allocated: Option<u64>,
  /// What it holds allocated by the names the resources were made under, the largest first; none listed in a frame
  /// report and where the backend reports none.
  pub sections: Vec<RenderMemorySection>,
}

impl RenderMemoryReport {
  /// The report of `memory`, with `peak_allocated` the most allocated seen so far.
  pub(crate) fn of(memory: &GpuMemory, peak_allocated: Option<u64>) -> Self {
    let budget: Option<GpuMemoryBudget> = memory.budget;

    Self {
      total: budget.map(|budget| budget.total),
      budget: budget.map(|budget| budget.budget),
      used: budget.map(|budget| budget.used),
      allocated: memory.allocated,
      resources: memory.resources,
      reserved: memory.reserved,
      peak_allocated,
      sections: memory.sections.clone(),
    }
  }
}
