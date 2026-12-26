use serde::Serialize;
use xrf_renderer_contract::RenderParticlesReport;

/// Particle systems of a level for agents, from [`RenderParticlesReport`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameParticlesReading {
  /// Playing effects, counting each effect of a group.
  pub(crate) effects: u32,
  /// Live particles.
  pub(crate) particles: u32,
  /// Effects updated on the last counted frame.
  pub(crate) simulated: u32,
  /// Effects drawn on the last counted frame.
  pub(crate) drawn: u32,
  /// Mean milliseconds a frame spent on simulation, on the render thread's workers.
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
