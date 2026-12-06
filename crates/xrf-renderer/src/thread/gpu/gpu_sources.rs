use crate::host::render_cache_store::RenderCacheStore;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::queue::render_workers::RenderWorkers;

/// Inputs for building GPU passes: shaders, host pool, and the driver pipeline cache store, if any.
#[derive(Clone, Copy)]
pub(crate) struct GpuSources<'a> {
  pub shaders: &'a ShaderLibrary,
  pub workers: &'a RenderWorkers,
  pub store: Option<&'a dyn RenderCacheStore>,
}
