use serde::Serialize;
use xrf_renderer_contract::RenderParticlesReport;

/// A level's particle systems as agents read them: counts, and the stepping time named with its unit, as
/// [`RenderParticlesReport`] keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameParticlesReading {
  /// Effects playing, each of a group's counted.
  pub(crate) effects: u32,
  /// Particles alive in them.
  pub(crate) particles: u32,
  /// Effects that took an update on the last frame counted.
  pub(crate) simulated: u32,
  /// Effects drawn on the last frame counted.
  pub(crate) drawn: u32,
  /// Mean milliseconds a frame spent stepping them, on the render thread's workers.
  pub(crate) simulation_time_ms: f32,
}

impl GameParticlesReading {
  /// Creates the reading of `particles`.
  pub fn of(particles: &RenderParticlesReport) -> Self {
    Self {
      effects: particles.effects,
      particles: particles.particles,
      simulated: particles.simulated,
      drawn: particles.drawn,
      simulation_time_ms: particles.simulation_time,
    }
  }
}
