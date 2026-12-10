use tauri::State;
use xrf_cache::{AppCache, AppCacheEviction, AppCachePolicy};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;

/// Prunes the application's caches by `policy`, the settings' limits: what went unused past its age goes, then the
/// least recently used past its size; once a day as the page starts, or now where `is_forced`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "prune_app_cache")]
pub(crate) async fn system_prune_app_cache(
  cache: State<'_, AppCache>,
  execution: State<'_, ExecutionState>,
  policy: AppCachePolicy,
  is_forced: bool,
) -> TauriResult<AppCacheEviction> {
  let cache: AppCache = cache.inner().clone();

  // Every entry is listed, and some removed, which grows with the caches.
  execution
    .run_blocking("Pruning the application's caches", move || {
      if is_forced {
        cache.prune(policy)
      } else {
        cache.prune_if_due(policy)
      }
    })
    .await
}
