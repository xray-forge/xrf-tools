use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

use crate::level::lights::level_lights::LevelLights;

/// Inputs of a host's effects: the scene's allocator of emitters, the level's lights, the emitters whose particles died,
/// and the level's particle library, `None` while it is not read or particles are not drawn, so that no effect
/// starts.
pub(crate) struct HostEffectSystems<'a> {
  pub emitters: &'a mut ProxyAllocator<RenderEmitter>,
  pub lights: &'a mut LevelLights,
  pub finished: &'a [ProxyHandle<RenderEmitter>],
  pub library: Option<&'a ParticleLibrary>,
}
