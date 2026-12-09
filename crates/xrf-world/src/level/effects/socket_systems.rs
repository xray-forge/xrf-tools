use xrf_particles::ParticleLibrary;
use xrf_renderer::ParticleEmitterProxy;
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

/// What the sockets' effects play with: the emitters the scene's posts name, those whose particles died, and the
/// effects and groups the level has, none while they are not read or not drawn, which starts none.
pub(crate) struct SocketSystems<'a> {
  pub emitters: &'a mut ProxyAllocator<ParticleEmitterProxy>,
  pub finished: &'a [ProxyHandle<ParticleEmitterProxy>],
  pub library: Option<&'a ParticleLibrary>,
}
