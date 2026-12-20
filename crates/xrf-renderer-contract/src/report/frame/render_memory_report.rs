use serde::{Deserialize, Serialize};

use crate::report::frame::render_memory_section::RenderMemorySection;
use crate::report::frame::render_streaming_pool_report::RenderStreamingPoolReport;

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
  /// What the streaming pools of the levels' textures and sectors hold; none before their first sweep.
  pub texture_pool: Option<RenderStreamingPoolReport>,
  pub geometry_pool: Option<RenderStreamingPoolReport>,
}
