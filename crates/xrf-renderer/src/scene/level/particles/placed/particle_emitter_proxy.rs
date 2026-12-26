use xrf_math::glam::Mat4;

use crate::scene::level::particles::placed::placed_objects::PlacedObjects;

/// Emitter the world placed: its transform, the seed of its effects' runs, whether it draws through the first-person
/// lens, and the effects playing at it.
pub(crate) struct ParticleEmitterProxy {
  pub transform: Mat4,
  pub seed: i32,
  pub is_first_person: bool,
  pub objects: PlacedObjects,
}

impl ParticleEmitterProxy {
  /// Creates an emitter with nothing playing.
  pub(crate) fn new(transform: Mat4, seed: i32, is_first_person: bool) -> Self {
    Self {
      transform,
      seed,
      is_first_person,
      objects: PlacedObjects::default(),
    }
  }
}
