use std::path::PathBuf;

use tauri::State;
use xrf_asset_pipeline::{GamedataCompiler, GamedataSurvey};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_job::JobHandle;

/// How each kind and level of the `rawdata` tree stands against the `gamedata` compiled from it, building and writing
/// nothing, on the pool.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "survey")]
pub(crate) async fn gamedata_survey(
  execution: State<'_, ExecutionState>,
  rawdata: PathBuf,
  gamedata: PathBuf,
) -> TauriResult<GamedataSurvey> {
  execution
    .run_blocking("Surveying rawdata", move || {
      GamedataCompiler::survey(&rawdata, &gamedata, &JobHandle::inert()).map_err(|error| error.to_string())
    })
    .await?
}
