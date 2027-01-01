use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_renderer_contract::{RenderParticleSimulation, RenderParticleStats, RenderParticleStep, RenderParticles};

use crate::level::particles::particle_simulation::ParticleSimulation;

/// A level's [`ParticleSimulation`] as the world and the renderer share it.
///
/// The two never wait for each other: the renderer joins its step within a frame, and the world changes the simulation
/// only as it advances to the next one.
pub(crate) struct SharedParticleSimulation(Mutex<ParticleSimulation>);

impl SharedParticleSimulation {
  pub(crate) fn new(simulation: ParticleSimulation) -> Self {
    Self(Mutex::new(simulation))
  }

  pub(crate) fn lock(&self) -> MutexGuard<'_, ParticleSimulation> {
    self.0.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl RenderParticleSimulation for SharedParticleSimulation {
  fn simulate(&self, step: &RenderParticleStep<'_>, particles: &mut RenderParticles) -> RenderParticleStats {
    self.lock().simulate(step, particles)
  }
}
