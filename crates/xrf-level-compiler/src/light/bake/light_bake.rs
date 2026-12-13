use std::time::Duration;

use crate::compile::level_compile_phase::LevelCompilePhase;
use crate::light::bake::light_bake_stats::LightBakeStats;

/// How a level's light was baked, for the light step's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LightBake {
  pub(crate) stats: LightBakeStats,
  /// The GPU that traced the lightmaps' and implicit maps' shadow rays, none where the CPU did.
  pub(crate) gpu: Option<String>,
  /// How long the bake took, within its geometry compile.
  pub(crate) duration: Duration,
  /// The bake's phases in order.
  pub(crate) phases: Vec<LevelCompilePhase>,
}
