use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_surface_record::ParticleSurfaceRecord;

/// Draw state of an effect's sprite: its blend, `None` when it draws no colour, whether it distorts, and its record.
pub(crate) struct ParticleSurface {
  pub blend: Option<ParticleBlend>,
  pub is_distorting: bool,
  pub record: ParticleSurfaceRecord,
}
