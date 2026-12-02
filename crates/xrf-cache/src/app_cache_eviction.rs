use serde::Serialize;

/// Result of a cache prune: whether it ran, and what it removed and kept.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppCacheEviction {
  /// Whether the prune ran; it skips when another instance holds the caches or one ran within the day.
  pub is_done: bool,
  pub removed_entries: u64,
  pub removed_bytes: u64,
  pub kept_entries: u64,
  pub kept_bytes: u64,
}
