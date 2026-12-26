use tauri::State;
use xrf_cache::{AppCache, AppCacheEviction, AppCachePolicy};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;

/// Prunes the application's caches by `policy`: entries unused past its age first, then the least recently used past
/// its size.
///
/// Nothing is pruned when a prune already ran within the day, unless `is_forced`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "prune_app_cache")]
pub(crate) async fn system_prune_app_cache(
  cache: State<'_, AppCache>,
  execution: State<'_, ExecutionState>,
  policy: AppCachePolicy,
  is_forced: bool,
) -> TauriResult<AppCacheEviction> {
  let cache: AppCache = cache.inner().clone();

  // On the pool, because every entry is listed.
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
