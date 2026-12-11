use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_source::{LevelConsoleDefaults, LevelConsolePart};

use crate::level::{LevelAnswer, SelectedLevels};

/// Describe what the open level's game runs its console with of how levels are lit and exposed: its `user.ltx` over
/// its shipped defaults; read again where a commit let the shipped ones go.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_console_defaults")]
pub(crate) async fn levels_describe_console_defaults(
  session_id: SessionId,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Arc<LevelConsoleDefaults>>> {
  LevelAnswer::read(
    &levels,
    &assets,
    &execution,
    session_id,
    "Reading the game's console defaults",
    LevelConsolePart::get,
  )
  .await
}
