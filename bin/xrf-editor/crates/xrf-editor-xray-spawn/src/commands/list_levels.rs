use std::path::PathBuf;

use tauri::State;
use xray_spawn_builder::{GameSpawnGamedata, SpawnListedLevel};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;

/// Lists the levels of `configs/game_levels.ltx` under `gamedata`, in its order, each marked by whether its directory
/// under `levels_root` holds `level.ai`, `level.spawn` and `level.game`.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_levels")]
pub(crate) async fn xray_spawn_list_levels(
  execution: State<'_, ExecutionState>,
  gamedata: PathBuf,
  levels_root: PathBuf,
) -> TauriResult<Vec<SpawnListedLevel>> {
  execution
    .run_blocking("Listing spawn levels", move || {
      GameSpawnGamedata::list_levels(&gamedata, &levels_root).map_err(String::from)
    })
    .await?
}
