use std::time::SystemTime;

use xrf_collections::BTreeMap;

use crate::stats::app_cache_store_usage::AppCacheStoreUsage;

/// What the caches hold on disk, measured by `AppCache::measure`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppCacheUsage {
  /// Usage of each client with a directory, by its name.
  pub stores: BTreeMap<String, AppCacheStoreUsage>,
  /// Time of the last prune; `None` before the first.
  pub last_prune: Option<SystemTime>,
}
