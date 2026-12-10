use xrf_engine_target::XrayEngine;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

/// What an update of the effects reads besides the frame's ambients: the effects and groups the level has and the
/// engine they play by, the emitters the scene's posts name, and the emitters whose particles died.
pub(crate) struct AmbientSystems<'a> {
  pub library: &'a ParticleLibrary,
  pub engine: XrayEngine,
  pub emitters: &'a mut ProxyAllocator<RenderEmitter>,
  pub finished: &'a [ProxyHandle<RenderEmitter>],
}
