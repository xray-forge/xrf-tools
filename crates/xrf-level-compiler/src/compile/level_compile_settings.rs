use xrf_level::LevelAiIdentity;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::light::bake::light_quality::LightQuality;
use crate::ray::ray_tracing::RayTracing;

/// How a level's compile runs, wherever its files come from and go to.
#[derive(Clone, Copy, Debug)]
pub struct LevelCompileSettings<'a> {
  /// The steps to run, each once in [`LevelCompileStep::ALL`]'s order whatever the order given; every step when empty.
  pub steps: &'a [LevelCompileStep],
  /// What traces the rays: the light step's lightmap and implicit map shadow rays, the details step's shadow rays and
  /// the AI step's corner rays.
  pub tracing: RayTracing<'a>,
  /// The covers the AI step computes: full ones traced against `build.cform`, or none, needing no `build.cform`.
  pub ai_covers: AiMapCovers,
  /// The identity of the AI map the level was decompiled from, which the AI step keeps while the graph is unchanged and
  /// the level holds no map to take it from.
  pub ai_identity: Option<LevelAiIdentity>,
  /// How finely the light step lights the level: `build.prj`'s settings, or a draft with a regenerated sun and fewer
  /// samples. It also decides the sun the geometry step writes to `build.lights`.
  pub light_quality: LightQuality,
}
