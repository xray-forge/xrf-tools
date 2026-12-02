use std::sync::Arc;

use xrf_renderer_core::PipelineCache;

use crate::context::gpu_context::GpuContext;
use crate::host::render_cache_store::RenderCacheStore;

/// Pipeline cache for building GPU passes, opened over the driver pipelines kept from the last run on this adapter and
/// driver.
pub(crate) struct KeptPipelines {
  pub cache: Arc<PipelineCache>,
  /// Driver pipeline cache key; `None` when the backend keeps none.
  pub key: Option<String>,
  /// Bytes kept.
  pub kept: usize,
}

impl KeptPipelines {
  /// Opens the cache for `context`'s device over what `store` kept for its adapter and driver; empty without a store.
  pub(crate) fn open(context: &GpuContext, store: Option<&dyn RenderCacheStore>) -> Self {
    let key: Option<String> = store.and(wgpu::util::pipeline_cache_key(&context.adapter.get_info()));
    let cached: Option<Vec<u8>> = store
      .zip(key.as_deref())
      .and_then(|(store, key)| store.read_cached(key));

    Self {
      cache: Arc::new(PipelineCache::with_driver_cache(&context.device, cached.as_deref())),
      kept: cached.map_or(0, |cached| cached.len()),
      key,
    }
  }
}
