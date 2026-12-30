use std::path::PathBuf;

use tauri::State;
use xray_asset_pipeline::{GamedataCompiler, GamedataSurvey};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_job::JobHandle;

/// Compares each kind and level of the `rawdata` tree with the `gamedata` compiled from it, building and writing
/// nothing.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "survey")]
pub(crate) async fn xray_gamedata_survey(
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
