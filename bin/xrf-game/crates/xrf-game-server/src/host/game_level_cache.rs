use xrf_cache::AppCacheStore;
use xrf_level_source::LevelCacheStore;

/// A level's cache as a client of the application caches, which track use and prune unused entries.
pub(crate) struct GameLevelCache {
  store: AppCacheStore,
}

impl GameLevelCache {
  pub(crate) fn new(store: AppCacheStore) -> Self {
    Self { store }
  }
}

impl LevelCacheStore for GameLevelCache {
  fn read_cached(&self, name: &str) -> Option<Vec<u8>> {
    self.store.read(name)
  }

  fn write_cached(&self, name: &str, bytes: &[u8]) {
    if let Err(error) = self.store.write(name, bytes) {
      log::warn!("The level's cache '{name}' was not kept, so the next open derives it again: {error}");
    }
  }
}
