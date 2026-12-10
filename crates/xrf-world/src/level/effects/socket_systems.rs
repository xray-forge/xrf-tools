use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

/// What the sockets' effects play with: the emitters the scene's posts name, those whose particles died, and the
/// effects and groups the level has, none while they are not read or not drawn, which starts none.
pub(crate) struct SocketSystems<'a> {
  pub emitters: &'a mut ProxyAllocator<RenderEmitter>,
  pub finished: &'a [ProxyHandle<RenderEmitter>],
  pub library: Option<&'a ParticleLibrary>,
}
