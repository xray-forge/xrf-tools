use std::time::Instant;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_level_source::{LevelEntry, LevelReport};
use xrf_vfs::XrayRoots;

/// Every compiled level the mounted roots hold, loose or archived alike, listed on the pool from a fresh search.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_levels")]
pub(crate) async fn levels_list_levels(
  roots: XrayRoots,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<Vec<LevelEntry>> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Listing levels", move || {
      let started: Instant = Instant::now();
      let entries: Vec<LevelEntry> =
        LevelEntry::list(&assets.search_fresh(&roots)?).map_err(|error| error.to_string())?;

      LevelReport::listed_levels(&entries, started);

      Ok(entries)
    })
    .await?
}
