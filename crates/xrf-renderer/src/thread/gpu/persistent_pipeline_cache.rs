use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_hash::ContentKey;
use xrf_renderer_core::PipelineCache;

use crate::context::gpu_context::GpuContext;

/// Pipeline cache for building GPU passes, loaded with what the last run on this adapter saved: the driver's pipelines
/// on Vulkan, the compiled shaders on D3D12.
pub(crate) struct PersistentPipelineCache {
  pub cache: Arc<PipelineCache>,
  /// Cache entry where the data is saved; `None` when the host keeps none or the backend has no such cache.
  entry: Option<PipelineCacheEntry>,
  /// Content key of the data saved last; `None` when nothing is saved. Locked for a whole save, so an older one never
  /// replaces a newer.
  saved: Mutex<Option<[u8; 16]>>,
}

/// Entry of the host's cache that holds the pipelines of one adapter.
struct PipelineCacheEntry {
  derived_data: Arc<dyn DerivedDataCache>,
  key: DerivedDataKey,
}

impl PersistentPipelineCache {
  /// Derived data bucket of the pipelines, keyed per adapter.
  pub(crate) const BUCKET: &'static str = "pipelines";

  /// Opens the cache for `context`'s device with what `derived_data` saved for its adapter, or empty without it.
  pub(crate) fn open(context: &GpuContext, derived_data: Option<&Arc<dyn DerivedDataCache>>) -> Self {
    let entry: Option<PipelineCacheEntry> = derived_data
      .zip(wgpu::util::pipeline_cache_key(&context.adapter.get_info()))
      .map(|(derived_data, adapter)| PipelineCacheEntry {
        derived_data: Arc::clone(derived_data),
        key: DerivedDataKey::of(Self::BUCKET, &[adapter.as_bytes()]),
      });
    let cached: Option<Vec<u8>> = entry.as_ref().and_then(|entry| entry.derived_data.get(entry.key));

    Self {
      cache: Arc::new(PipelineCache::with_driver_cache(&context.device, cached.as_deref())),
      saved: Mutex::new(cached.map(|cached| ContentKey::of(&cached))),
      entry,
    }
  }

  /// Creates one over `cache` that is never saved.
  #[cfg(test)]
  pub(crate) fn in_memory(cache: Arc<PipelineCache>) -> Self {
    Self {
      cache,
      entry: None,
      saved: Mutex::new(None),
    }
  }

  /// Returns whether nothing is saved for this adapter yet.
  pub(crate) fn is_unsaved(&self) -> bool {
    self.lock_saved().is_none()
  }

  /// Saves the cache's data for the next start when it differs from what was saved before.
  ///
  /// The data can also shrink, because D3D12's drops shaders that stay unused. Composition, grids and feature units
  /// create pipelines on demand, so it keeps changing after the start.
  pub(crate) fn save(&self) {
    xrf_profiler::scope!("save pipeline cache");

    let Some(entry) = &self.entry else {
      return;
    };
    let mut saved: MutexGuard<'_, Option<[u8; 16]>> = self.lock_saved();
    let Some(data) = self.cache.get_driver_data() else {
      return;
    };
    let content: Option<[u8; 16]> = Some(ContentKey::of(&data));

    if content != *saved {
      entry.derived_data.put(entry.key, &data);
      *saved = content;
    }
  }

  fn lock_saved(&self) -> MutexGuard<'_, Option<[u8; 16]>> {
    self.saved.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
