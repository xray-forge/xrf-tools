use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_presentation::LevelObjectsDescription;

use crate::level::{LevelAnswer, SelectedLevels};

/// Describes the open level's objects and the names of their visuals, without reading a visual. Fails when the spawn
/// cannot be read.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_objects")]
pub(crate) async fn levels_describe_objects(
  session_id: SessionId,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<LevelObjectsDescription>> {
  LevelAnswer::read(
    &levels,
    &assets,
    &execution,
    session_id,
    "Describing the level objects",
    LevelObjectsDescription::read,
  )
  .await
}
