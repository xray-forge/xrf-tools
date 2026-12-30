use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xray_spawn_builder::GameSpawnRequest;
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_fs::format_path;
use xrf_job::JobProgress;
use xrf_ltx::LtxDialect;

use crate::build::{SpawnBuild, SpawnBuildResult};

/// Builds a game spawn from a game's levels as a job and publishes it, as a commit when mounted.
///
/// The job can be cancelled until it writes. `is_dltx` reads the game's configs with the DLTX patch dialect.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "build_spawn")]
pub(crate) async fn xray_spawn_build_spawn(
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
