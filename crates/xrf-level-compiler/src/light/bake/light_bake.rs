use std::time::Duration;

use crate::compile::level_compile_phase::LevelCompilePhase;
use crate::light::bake::light_bake_stats::LightBakeStats;
use crate::ray::ray_trace_device::RayTraceDevice;

/// How a level's light was baked, for the light step's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LightBake {
  pub(crate) stats: LightBakeStats,
  /// What traced the lightmaps' and implicit maps' shadow rays.
  pub(crate) traced_on: RayTraceDevice,
  /// How long the bake took, within its geometry compile.
  pub(crate) duration: Duration,
  /// The bake's phases in order.
  pub(crate) phases: Vec<LevelCompilePhase>,
}
