use std::sync::Arc;

use xrf_cache::DerivedDataCache;
use xrf_renderer_features::ShaderLibrary;
use xrf_streaming::LoadWorkers;

/// Inputs for building GPU passes: the shaders, the host's pool, and the cache for derived data, if any.
#[derive(Clone, Copy)]
pub(crate) struct GpuBuildInputs<'a> {
  pub shaders: &'a ShaderLibrary,
  pub workers: &'a LoadWorkers,
  pub derived_data: Option<&'a Arc<dyn DerivedDataCache>>,
}
