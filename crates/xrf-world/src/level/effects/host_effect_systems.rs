use crate::level::lights::level_lights::LevelLights;
use crate::level::particles::particle_simulation::ParticleSimulation;

/// Systems that a host's effects and lights play in.
pub(crate) struct HostEffectSystems<'a> {
  /// Simulation of the level's particles, or `None` until they are read.
  pub simulation: Option<&'a mut ParticleSimulation>,
  /// Whether the driving view draws particles; while it does not, no effect starts.
  pub is_particle_drawn: bool,
  pub lights: &'a mut LevelLights,
}
