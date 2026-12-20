use xrf_cache::{AppCache, AppCacheStore};
use xrf_renderer_contract::RenderCacheStore;

/// Renderer cache as a client of the application caches, which track use and prune unused entries.
pub struct DiskCacheStore {
  store: AppCacheStore,
}

impl DiskCacheStore {
  /// Client name and folder for the driver's compiled pipelines and the textures the renderer derives.
  pub const CLIENT: &'static str = "renderer";

  /// Creates the renderer cache within `cache`.
  pub fn new(cache: &AppCache) -> Self {
    Self {
      store: cache.get_store(Self::CLIENT),
    }
  }
}

impl RenderCacheStore for DiskCacheStore {
  fn read_cached(&self, name: &str) -> Option<Vec<u8>> {
    self.store.read(name)
  }

  fn write_cached(&self, name: &str, bytes: &[u8]) {
    if let Err(error) = self.store.write(name, bytes) {
      log::warn!("The renderer's cache '{name}' cannot be kept: {error}");
    }
  }
}
