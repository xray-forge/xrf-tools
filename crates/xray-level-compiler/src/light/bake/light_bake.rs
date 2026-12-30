use std::time::Duration;

use xrf_job::JobSpan;

use crate::light::bake::light_bake_stats::LightBakeStats;
use crate::ray::ray_trace_device::RayTraceDevice;

/// Bake of a level's light, for the light step's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LightBake {
  pub(crate) stats: LightBakeStats,
  /// Device that traced the shadow rays.
  pub(crate) traced_on: RayTraceDevice,
  /// Run time of the bake, within its geometry compile.
  pub(crate) duration: Duration,
  /// Spans of the bake, in start order.
  pub(crate) phases: Vec<JobSpan>,
}
