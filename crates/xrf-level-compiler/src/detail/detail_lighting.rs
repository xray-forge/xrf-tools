use xrf_level::LevelDetailsFile;

use crate::detail::detail_slot_counts::DetailSlotCounts;
use crate::ray::ray_trace_device::RayTraceDevice;

/// A level's details lit: what xrDO_Light writes as `level.details`, how its slots were met, and what traced its
/// shadow rays.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailLighting {
  /// `build.details` with every slot's bare corners cleared and every lit slot's light set.
  pub details: LevelDetailsFile,
  pub counts: DetailSlotCounts,
  pub traced_on: RayTraceDevice,
}
