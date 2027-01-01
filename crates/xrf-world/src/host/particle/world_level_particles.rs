use xrf_particles::{ParticleCollider, ParticleEngineProfile, ParticleLibrary};
use xrf_renderer_contract::RenderParticleSprite;

use crate::host::particle::world_particle_placement::WorldParticlePlacement;

/// Particle systems of a level as its loader reads them.
pub struct WorldLevelParticles {
  pub library: ParticleLibrary,
  pub profile: ParticleEngineProfile,
  pub placements: Vec<WorldParticlePlacement>,
  /// Sprite of each effect of the library, in the library's order.
  ///
  /// Its textures are read through [`xrf_renderer_contract::RenderAssetSource::read_texture`] by the names in its
  /// material.
  pub sprites: Vec<RenderParticleSprite>,
  /// Collision form of the level, or `None` when it cannot be read; effects then collide with nothing.
  pub collider: Option<Box<dyn ParticleCollider>>,
}
