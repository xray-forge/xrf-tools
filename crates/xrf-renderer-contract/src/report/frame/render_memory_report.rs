use serde::{Deserialize, Serialize};

use crate::report::frame::render_memory_section::RenderMemorySection;
use crate::report::frame::render_streaming_pool_report::RenderStreamingPoolReport;

/// GPU memory that the renderer holds, and the GPU's own memory.
///
/// `reserved` and `sections` need a walk of every allocation, so they are filled only in a report requested with
/// sections.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderMemoryReport {
  /// Bytes of the GPU's own memory. `budget` is what the system lets this process hold now, and `used` what it holds,
  /// including DLSS and the driver.
  ///
  /// `None` when the backend or driver does not report them.
  pub total: Option<u64>,
  pub budget: Option<u64>,
  pub used: Option<u64>,
  /// Bytes allocated for the renderer's textures, buffers and targets, or `None` when the backend does not count them.
  pub allocated: Option<u64>,
  /// Number of buffers and textures the renderer holds, or `None` when the backend does not count them.
  ///
  /// A count that stays up after a level closes shows a leak.
  pub resources: Option<u64>,
  /// Bytes the GPU allocator reserved in its blocks; `None` in a frame report, or when the backend does not report it.
  pub reserved: Option<u64>,
  /// Highest `allocated` seen in any report since the renderer started, or `None` when the backend does not count it.
  pub peak_allocated: Option<u64>,
  /// Allocated memory by resource name, largest first; empty in a frame report, or when the backend does not report it.
  pub sections: Vec<RenderMemorySection>,
  /// Streaming pools of the levels' textures and sectors; `None` before they are first swept.
  pub texture_pool: Option<RenderStreamingPoolReport>,
  pub geometry_pool: Option<RenderStreamingPoolReport>,
}
