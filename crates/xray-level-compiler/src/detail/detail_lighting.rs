use xray_level::LevelDetailsFile;

use crate::detail::detail_slot_counts::DetailSlotCounts;
use crate::ray::ray_trace_device::RayTraceDevice;

/// Lit details of a level, with the slot counts and the device that traced.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailLighting {
  /// Contents of `level.details`: `build.details` with bare corners cleared and light set.
  pub details: LevelDetailsFile,
  pub counts: DetailSlotCounts,
  pub traced_on: RayTraceDevice,
}
