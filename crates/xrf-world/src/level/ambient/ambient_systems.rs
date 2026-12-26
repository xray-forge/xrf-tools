use xrf_engine_target::XrayEngine;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

/// Inputs of an ambient effect update besides the frame's ambients: the particle library and engine, the scene's
/// emitter allocator, and the emitters whose particles died.
pub(crate) struct AmbientSystems<'a> {
  pub library: &'a ParticleLibrary,
  pub engine: XrayEngine,
  pub emitters: &'a mut ProxyAllocator<RenderEmitter>,
  pub finished: &'a [ProxyHandle<RenderEmitter>],
}
