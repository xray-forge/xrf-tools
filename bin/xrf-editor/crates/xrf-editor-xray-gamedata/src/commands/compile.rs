use std::path::PathBuf;
use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_build_info::BuildInfo;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::CompilerLibraries;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_fs::format_path;
use xrf_job::JobProgress;

use crate::ipc::xray_gamedata::XRAY_GAMEDATA_JOB_COMPILE;
use crate::request::GamedataCompileRequest;
use crate::round_trip::GamedataCompileSummary;

/// Compiles a rawdata tree into a gamedata as `xrf-cli xray-gamedata compile` does. One compile runs at a time and can
/// be cancelled until it writes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "compile")]
pub(crate) async fn xray_gamedata_compile(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  build: State<'_, BuildInfo>,
  libraries: State<'_, CompilerLibraries>,
  request: GamedataCompileRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<GamedataCompileSummary> {
  log::info!(
    "Compiling rawdata: {} into {}",
    format_path(&request.rawdata),
    format_path(&request.gamedata)
  );

  let tool: String = build.get_tool_version();
  let dxc: Option<PathBuf> = libraries.dxc.clone();
  let start: JobStart = JobStart::new(job_id, XRAY_GAMEDATA_JOB_COMPILE)
    .with_request(&request)
    .with_kind_exclusion()
    .with_resources(vec![JobResource::tree(request.gamedata.clone())])
    .with_progress(progress);

  registry
    .run(
      &execution,
      start,
      move |job| GamedataCompileSummary::run(request, tool, dxc, &job),
      |summary| summary.outcome,
    )
    .await
}
