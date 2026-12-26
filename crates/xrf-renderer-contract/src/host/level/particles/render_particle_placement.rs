use crate::host::level::particles::render_particle_source::RenderParticleSource;

/// Particle system placed on a level.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderParticlePlacement {
  pub source: RenderParticleSource,
  /// Transform in engine space, the space of the simulation, as sixteen floats column by column.
  pub transform: [f32; 16],
  /// Name of the object motion that moves the zone from `transform` each frame, or `None` for one that stands still.
  ///
  /// A torrid zone's idle effect uses it (`CTorridZone`).
  pub motion: Option<String>,
}
