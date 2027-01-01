use xrf_math::glam::Vec2;

use crate::host::level::ai_map::render_level_ai_map::RenderLevelAiMap;
use crate::host::level::grass::render_level_grass::RenderLevelGrass;
use crate::host::level::helpers::render_level_helpers::RenderLevelHelpers;
use crate::host::level::particles::render_particle_definitions::RenderParticleDefinitions;

/// Part of a level that the world has read completely; it replaces the one the scene holds.
pub enum RenderLevelPart {
  /// Places that stay dry in the rain, as around a fire, in `x` and `z`; puddles keep clear of them.
  DrySpots(Vec<Vec2>),
  /// Grass, or `None` for a level without a detail library.
  Grass(Option<RenderLevelGrass>),
  /// Helpers of the level's objects.
  Helpers(RenderLevelHelpers),
  /// Definitions of the level's particles; the world places the emitters separately.
  Particles(RenderParticleDefinitions),
  /// AI map of the debug views, or `None` for a level without one.
  AiMap(Option<RenderLevelAiMap>),
}
