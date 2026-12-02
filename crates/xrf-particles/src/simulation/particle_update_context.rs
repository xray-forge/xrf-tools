use crate::simulation::particle_collider::ParticleCollider;
use crate::simulation::particle_engine_profile::ParticleEngineProfile;
use crate::simulation::particle_library::ParticleLibrary;

/// What an update reads from outside its effects: the library children come from, the engine's profile and the level.
#[derive(Clone, Copy)]
pub struct ParticleUpdateContext<'a> {
  pub library: &'a ParticleLibrary,
  pub profile: &'a ParticleEngineProfile,
  /// The surfaces colliding effects meet; none collides with nothing.
  pub collider: Option<&'a dyn ParticleCollider>,
}
