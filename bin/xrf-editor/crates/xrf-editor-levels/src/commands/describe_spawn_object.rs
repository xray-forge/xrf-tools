use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_error::XrfError;
use xrf_level_source::{LevelSpawnObjectDetails, LevelSpawnPart};

use crate::level::{LevelAnswer, SelectedLevels};

/// Describe one of the open level's spawned objects, by its index among them, as a level object's spawn id names it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_spawn_object")]
pub(crate) async fn levels_describe_spawn_object(
  session_id: SessionId,
  index: u32,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<LevelSpawnObjectDetails>> {
  LevelAnswer::read(
    &levels,
    &assets,
    &execution,
    session_id,
    "Describing a level spawned object",
    move |current, search| {
      let spawn = LevelSpawnPart::get(current, search)?;

      spawn
        .objects
        .get(index as usize)
        .map(LevelSpawnObjectDetails::of)
        .ok_or_else(|| XrfError::new_not_found_error(format!("The level spawns no object {index}")))
    },
  )
  .await
}
