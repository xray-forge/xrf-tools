use crate::host::level::particles::render_particle_stats::RenderParticleStats;
use crate::host::level::particles::render_particle_step::RenderParticleStep;
use crate::host::level::particles::render_particles::RenderParticles;

/// Simulation of a level's particles, which the application implements and the renderer runs.
///
/// The application decides what plays where. The renderer runs a step once a frame in which a view draws the particles,
/// since it alone knows which views are drawn. It does so beside its own work, and joins the step before it asks the
/// world for the next frame.
pub trait RenderParticleSimulation: Send + Sync {
  /// Moves the particles to the time of `step`, and adds to `particles`, which is empty, the effects its views may see.
  ///
  /// An effect outside all of [`RenderParticleStep::frustums`] is left out, unless it is a first-person one.
  fn simulate(&self, step: &RenderParticleStep<'_>, particles: &mut RenderParticles) -> RenderParticleStats;
}
