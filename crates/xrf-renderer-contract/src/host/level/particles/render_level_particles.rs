use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_material::ParticleMaterial;
use xrf_particles::{ParticleCollider, ParticleEngineProfile, ParticleLibrary};

use crate::host::level::particles::render_particle_placement::RenderParticlePlacement;

/// Particle systems of a level as its loader reads them.
pub struct RenderLevelParticles {
  pub library: Arc<ParticleLibrary>,
  pub profile: ParticleEngineProfile,
  pub placements: Vec<RenderParticlePlacement>,
  /// Material of each effect that any placement can play, by effect name.
  ///
  /// Its textures are read through [`crate::RenderAssetSource::read_texture`] by the names in the material.
  pub materials: HashMap<String, ParticleMaterial>,
  /// Collision form of the level, or `None` when it cannot be read; effects then collide with nothing.
  pub collider: Option<Arc<dyn ParticleCollider>>,
}
