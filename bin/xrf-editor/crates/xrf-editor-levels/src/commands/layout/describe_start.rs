use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_source::{LevelStart, LevelStartPart};

use crate::level::{LevelAnswer, SelectedLevels};

/// Describes the open level's start position, or none when the viewer must choose one.
///
/// Call again after a commit that invalidates it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_start")]
pub(crate) async fn levels_describe_start(
  session_id: SessionId,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Option<LevelStart>>> {
  LevelAnswer::get(
    &levels,
    &assets,
    &execution,
    session_id,
    "Describing where the level starts",
    LevelStartPart::get,
  )
  .await
}
