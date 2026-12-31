use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{RenderEmitter, RenderPlacedLight};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

/// Inputs of a host's effects: the scene's allocators of emitters and placed lights, the emitters whose particles
/// died, and the level's particle library, `None` while it is not read or particles are not drawn, so that no effect
/// starts.
pub(crate) struct HostEffectSystems<'a> {
  pub emitters: &'a mut ProxyAllocator<RenderEmitter>,
  pub light_handles: &'a mut ProxyAllocator<RenderPlacedLight>,
  pub finished: &'a [ProxyHandle<RenderEmitter>],
  pub library: Option<&'a ParticleLibrary>,
}
