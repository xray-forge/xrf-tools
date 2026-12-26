use crate::simulation::particle_collider::ParticleCollider;
use crate::simulation::particle_engine_profile::ParticleEngineProfile;
use crate::simulation::particle_library::ParticleLibrary;

/// Outside inputs of an update: the library that children come from, the engine's profile and the level's surfaces.
#[derive(Clone, Copy)]
pub struct ParticleUpdateContext<'a> {
  pub library: &'a ParticleLibrary,
  pub profile: &'a ParticleEngineProfile,
  /// Surfaces for colliding effects; without one, nothing collides.
  pub collider: Option<&'a dyn ParticleCollider>,
}
