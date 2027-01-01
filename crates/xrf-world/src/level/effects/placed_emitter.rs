use xrf_renderer_core::ProxyHandle;

use crate::host::particle::world_particle_source::WorldParticleSource;
use crate::level::particles::particle_emitter::ParticleEmitter;

/// Placement of a level's particles: its emitter, what plays there, and whether a campfire was lit when last placed.
pub(crate) struct PlacedEmitter {
  pub emitter: ProxyHandle<ParticleEmitter>,
  pub source: WorldParticleSource,
  /// Object motion that moves the placement's zone each frame.
  pub motion: Option<String>,
  pub campfire_lit: Option<bool>,
}
