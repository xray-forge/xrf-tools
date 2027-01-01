use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_material::ParticleMaterial;
use xrf_particles::{ParticleCollider, ParticleEngineProfile, ParticleLibrary};

use crate::host::particle::world_particle_placement::WorldParticlePlacement;

/// Particle systems of a level as its loader reads them.
pub struct WorldLevelParticles {
  pub library: Arc<ParticleLibrary>,
  pub profile: ParticleEngineProfile,
  pub placements: Vec<WorldParticlePlacement>,
  /// Material of each effect that any placement can play, by effect name.
  ///
  /// Its textures are read through [`xrf_renderer_contract::RenderAssetSource::read_texture`] by the names in the
  /// material.
  pub materials: HashMap<String, ParticleMaterial>,
  /// Collision form of the level, or `None` when it cannot be read; effects then collide with nothing.
  pub collider: Option<Arc<dyn ParticleCollider>>,
}
