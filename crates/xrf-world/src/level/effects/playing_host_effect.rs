use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_host_anchor::WorldHostAnchor;
use crate::level::particles::particle_emitter::ParticleEmitter;

/// Playing effect of a host: its emitter, and the anchor it follows, if any.
pub(crate) struct PlayingHostEffect {
  pub emitter: ProxyHandle<ParticleEmitter>,
  pub following: Option<WorldHostAnchor>,
}
