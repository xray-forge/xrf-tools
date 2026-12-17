use xrf_math::glam::Mat4;

use crate::scene::level::particles::placed::placed_objects::PlacedObjects;

/// One emitter of a level's particles, as the world placed it: where it stands, the seed its effects' runs start
/// from, whether its particles are drawn through the first-person lens, and what plays at it.
pub(crate) struct ParticleEmitterProxy {
  pub transform: Mat4,
  pub seed: i32,
  pub is_first_person: bool,
  pub objects: PlacedObjects,
}

impl ParticleEmitterProxy {
  /// An emitter nothing plays at yet.
  pub(crate) fn new(transform: Mat4, seed: i32, is_first_person: bool) -> Self {
    Self {
      transform,
      seed,
      is_first_person,
      objects: PlacedObjects::default(),
    }
  }
}
