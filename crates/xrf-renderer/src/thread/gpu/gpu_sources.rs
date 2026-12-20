use std::sync::Arc;

use xrf_cache::DerivedDataCache;
use xrf_streaming::LoadWorkers;

use crate::shader::shader_library::ShaderLibrary;

/// Inputs for building GPU passes: shaders, host pool, and the cache the renderer keeps what it derives in, if any.
#[derive(Clone, Copy)]
pub(crate) struct GpuSources<'a> {
  pub shaders: &'a ShaderLibrary,
  pub workers: &'a LoadWorkers,
  pub derived_data: Option<&'a Arc<dyn DerivedDataCache>>,
}
