use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_build_info::BuildInfo;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_fs::format_path;
use xrf_job::JobProgress;

use crate::ipc::xray_gamedata::XRAY_GAMEDATA_JOB_DECOMPILE;
use crate::request::GamedataDecompileRequest;
use crate::round_trip::GamedataDecompileSummary;

/// Decompiles a gamedata into a rawdata tree as `xrf-cli xray-gamedata decompile` does. One decompile runs at a time
/// and can be cancelled.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "decompile")]
pub(crate) async fn xray_gamedata_decompile(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  build: State<'_, BuildInfo>,
  request: GamedataDecompileRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<GamedataDecompileSummary> {
  log::info!(
    "Decompiling gamedata: {} into {}",
    format_path(&request.gamedata),
    format_path(&request.rawdata)
  );

  let tool: String = build.get_tool_version();
  let start: JobStart = JobStart::new(job_id, XRAY_GAMEDATA_JOB_DECOMPILE)
    .with_request(&request)
    .with_kind_exclusion()
    .with_resources(vec![JobResource::tree(request.rawdata.clone())])
    .with_progress(progress);

  registry
    .run(
      &execution,
      start,
      move |job| GamedataDecompileSummary::run(&request, tool, &job),
      |summary| summary.outcome,
    )
    .await
}
