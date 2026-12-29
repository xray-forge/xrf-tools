use xrf_particles::ParticleEffectInstance;

use crate::scene::level::particles::particle_surface::ParticleSurface;

/// Effect placed in a level, with the surface it draws with and that surface's index.
#[derive(Clone, Copy)]
pub(crate) struct ParticleEffectDraw<'a> {
  pub effect: &'a ParticleEffectInstance,
  pub surface: &'a ParticleSurface,
  pub surface_index: u32,
  /// Whether it is seen through the first-person lens instead of the camera's own.
  pub is_first_person: bool,
}
