use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_environment::WeatherCycleId;
use xrf_level_source::{LevelEnvironmentPart, LevelWeatherCycle};

use crate::level::{LevelAnswer, SelectedLevels};

/// Read any cycle or effect of the game as the open level's engine loads it, for a viewer playing one the level does
/// not offer itself.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_level_cycle")]
pub(crate) async fn levels_read_level_cycle(
  session_id: SessionId,
  cycle: WeatherCycleId,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<LevelWeatherCycle>> {
  LevelAnswer::read(
    &levels,
    &assets,
    &execution,
    session_id,
    "Reading a weather cycle",
    move |current, search| LevelEnvironmentPart::get(current, search)?.read_cycle(&cycle),
  )
  .await
}
