use xray_level::LevelAiIdentity;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::light::bake::light_quality::LightQuality;
use crate::ray::ray_tracing::RayTracing;

/// Settings of a level's compile, independent of the source and destination of its files.
#[derive(Clone, Copy, Debug)]
pub struct LevelCompileSettings<'a> {
  /// Steps to run, always in [`LevelCompileStep::ALL`]'s order; every step when empty.
  pub steps: &'a [LevelCompileStep],
  /// Tracer of the shadow rays of the light and details steps and the corner rays of the AI step.
  pub tracing: &'a RayTracing,
  /// Covers the AI step computes.
  pub ai_covers: AiMapCovers,
  /// Identity of the AI map the level was decompiled from, kept while the graph is unchanged and used only when the
  /// level has no map.
  pub ai_identity: Option<LevelAiIdentity>,
  /// Quality of the light step. It also decides the sun the geometry step writes to `build.lights`.
  pub light_quality: LightQuality,
}
