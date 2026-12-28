use crate::alloc::staged_lane::StagedLane;
use crate::alloc::staging_buffer::StagingBuffer;

/// Lanes staged together (`UploadContext::stage_lanes`), packed into pages.
#[derive(Debug, Default)]
pub struct StagedLanes {
  /// Buffers to recall once the copies from them are recorded.
  pub pages: Vec<StagingBuffer>,
  /// One for each lane given, in order.
  pub lanes: Vec<StagedLane>,
}
