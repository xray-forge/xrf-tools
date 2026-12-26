use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_source::{LevelMapDescription, LevelMapPart};

use crate::level::{LevelAnswer, SelectedLevels};

/// Describes the area the open level's map covers, from its `level.ltx`, or none when it sets no map.
///
/// Call again after a commit that invalidates it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_level_map")]
pub(crate) async fn levels_describe_level_map(
  session_id: SessionId,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Option<LevelMapDescription>>> {
  LevelAnswer::get(
    &levels,
    &assets,
    &execution,
    session_id,
    "Describing the level's map",
    LevelMapPart::get,
  )
  .await
}
