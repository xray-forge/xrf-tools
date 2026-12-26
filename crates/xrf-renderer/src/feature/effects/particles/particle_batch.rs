use crate::scene::level::particles::particle_blend::ParticleBlend;

/// Run of particle quads with one blend, in draw order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ParticleBatch {
  pub blend: ParticleBlend,
  /// First quad and number of quads.
  pub first: u32,
  pub count: u32,
}
