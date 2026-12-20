use std::sync::Arc;

use xrf_renderer_contract::RenderCacheStore;
use xrf_streaming::LoadWorkers;

use crate::shader::shader_library::ShaderLibrary;

/// Inputs for building GPU passes: shaders, host pool, and the store the renderer keeps what it learns in, if any.
#[derive(Clone, Copy)]
pub(crate) struct GpuSources<'a> {
  pub shaders: &'a ShaderLibrary,
  pub workers: &'a LoadWorkers,
  pub store: Option<&'a Arc<dyn RenderCacheStore>>,
}
