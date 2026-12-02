use serde::{Deserialize, Serialize};

/// Retention policy of application caches.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCachePolicy {
  /// Days an entry may go unread before it is removed.
  pub unused_days: u32,
  /// Total bytes all caches may hold; past it the least recently used entries are removed.
  pub size_limit: u64,
}

/// Default policy: a week unused and five gibibytes in total.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const DEFAULT_APP_CACHE_POLICY: AppCachePolicy = AppCachePolicy {
  unused_days: 7,
  size_limit: 5 << 30,
};

impl Default for AppCachePolicy {
  fn default() -> Self {
    DEFAULT_APP_CACHE_POLICY
  }
}
