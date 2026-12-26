use std::sync::Arc;

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_renderer_core::PipelineCache;

use crate::context::gpu_context::GpuContext;

/// Pipeline cache for building GPU passes, loaded with the driver pipelines saved by the last run on this adapter and
/// driver.
pub(crate) struct KeptPipelines {
  pub cache: Arc<PipelineCache>,
  /// Key the driver's pipelines are saved under; `None` when the backend has no such cache.
  pub key: Option<DerivedDataKey>,
  /// Size of the saved cache in bytes.
  pub kept: usize,
}

impl KeptPipelines {
  /// Derived data bucket of the driver's compiled pipelines, keyed per adapter and driver.
  pub(crate) const BUCKET: &'static str = "pipelines";

  /// Opens the cache for `context`'s device with what `derived_data` saved for its adapter and driver, or empty without
  /// it.
  pub(crate) fn open(context: &GpuContext, derived_data: Option<&dyn DerivedDataCache>) -> Self {
    let key: Option<DerivedDataKey> = derived_data
      .and(wgpu::util::pipeline_cache_key(&context.adapter.get_info()))
      .map(|driver| DerivedDataKey::of(Self::BUCKET, &[driver.as_bytes()]));
    let cached: Option<Vec<u8>> = derived_data
      .zip(key)
      .and_then(|(derived_data, key)| derived_data.get(key));

    Self {
      cache: Arc::new(PipelineCache::with_driver_cache(&context.device, cached.as_deref())),
      kept: cached.map_or(0, |cached| cached.len()),
      key,
    }
  }
}
