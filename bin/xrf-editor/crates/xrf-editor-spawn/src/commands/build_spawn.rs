use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_job::JobProgress;
use xrf_ltx::LtxDialect;
use xrf_spawn_builder::GameSpawnRequest;
use xrf_utils::format_path;

use crate::build::{SpawnBuild, SpawnBuildResult};

/// Build a game spawn from a game's levels, as `spawn build` does, as a job cancellable until it writes, and publish it
/// as a commit when mounted. The game's configs are read with the DLTX patch dialect where `is_dltx` asks, as
/// `spawn build --dltx` does.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "build_spawn")]
pub(crate) async fn spawn_build_spawn(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  assets: State<'_, AssetMountState>,
  request: GameSpawnRequest,
  is_dltx: bool,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<SpawnBuildResult> {
  log::info!(
    "Building spawn: {} from {}",
    format_path(&request.get_spawn_path()),
    format_path(&request.get_levels_root())
  );

  let dialect: Arc<dyn LtxDialect> = DltxDialect::select(is_dltx);
  let assets: AssetMountState = assets.inner().clone();

  registry
    .run(
      &execution,
      SpawnBuild::start(&request, job_id, progress),
      move |job| SpawnBuild::build(&request, dialect.as_ref(), &job, &assets),
      |result| result.outcome,
    )
    .await
}
