use crate::simulation::pool::particle::Particle;

/// A particle's birth or death, which the engine reports through `b_cb` and `d_cb`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ParticleEvent {
  /// A particle as it was born, appended at the end of the effect.
  Birth(Particle),
  /// A particle as it died, and its index before the last one was moved into its place.
  Death { index: usize, particle: Particle },
}
