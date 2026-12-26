use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

/// Inputs of the socket effects: the scene's emitter allocator, the emitters whose particles died, and the level's
/// particle library, `None` while it is not read or particles are not drawn, so that no effect starts.
pub(crate) struct SocketSystems<'a> {
  pub emitters: &'a mut ProxyAllocator<RenderEmitter>,
  pub finished: &'a [ProxyHandle<RenderEmitter>],
  pub library: Option<&'a ParticleLibrary>,
}
