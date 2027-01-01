use xrf_math::glam::Mat4;

use crate::level::particles::emitter_effects::EmitterEffects;

/// Emitter of a level's particles: its place in engine space, the seed of its effects' runs, whether it is seen through
/// the first-person lens, and the effects playing at it.
pub(crate) struct ParticleEmitter {
  pub transform: Mat4,
  pub seed: i32,
  pub is_first_person: bool,
  pub effects: EmitterEffects,
}
