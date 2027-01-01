use xrf_level_source::LevelTextureReference;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderParticleSprite;
use xrf_world::WorldParticlePlacement;

/// Level particle systems for the world.
pub struct PackedLevelParticles {
  pub library: ParticleLibrary,
  pub placements: Vec<WorldParticlePlacement>,
  /// Sprite of each effect of the library, in the library's order.
  pub sprites: Vec<RenderParticleSprite>,
  pub textures: Vec<LevelTextureReference>,
}
