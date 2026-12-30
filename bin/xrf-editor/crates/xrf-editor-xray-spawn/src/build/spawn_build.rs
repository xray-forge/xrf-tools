use tauri::ipc::Channel;
use uuid::Uuid;
use xray_spawn_builder::{GameSpawnGamedata, GameSpawnRequest};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::jobs::{JobResource, JobStart};
use xrf_error::XrfResult;
use xrf_job::{JobHandle, JobOutcome, JobProgress};
use xrf_ltx::LtxDialect;

use crate::build::SpawnBuildResult;
use crate::build::spawn_staged_writer::SpawnStagedWriter;
use crate::ipc::xray_spawn::XRAY_SPAWN_JOB_BUILD;

/// Job that builds a game spawn as `xrf-cli xray-spawn build` does.
///
/// One build runs at a time and holds the spawn file it writes. A build can be cancelled between stages until it
/// writes.
pub(crate) struct SpawnBuild;

impl SpawnBuild {
  /// Returns the registry entry of the job: its kind, one run at a time, and the spawn file it holds.
  pub(crate) fn start(request: &GameSpawnRequest, job_id: Uuid, progress: Channel<JobProgress>) -> JobStart {
    JobStart::new(job_id, XRAY_SPAWN_JOB_BUILD)
      .with_request(request)
      .with_kind_exclusion()
      .with_resources(vec![JobResource::file(request.get_spawn_path())])
      .with_progress(progress)
  }

  /// Builds the spawn, reading the game's configs under `dialect`, and publishes it through `assets`.
  ///
  /// A build that fails after a cancel ends as cancelled, with nothing written.
  ///
  /// # Errors
  ///
  /// Returns the error of [`GameSpawnGamedata::build_into`] when the job was not cancelled, or that of the publish.
  pub(crate) fn build(
    request: &GameSpawnRequest,
    dialect: &dyn LtxDialect,
    job: &JobHandle,
    assets: &AssetMountState,
  ) -> XrfResult<SpawnBuildResult> {
    let mut writer: SpawnStagedWriter = SpawnStagedWriter::default();

    match GameSpawnGamedata::build_into(request, dialect, job, &mut writer) {
      Ok(spawn) => {
        writer.publish(assets)?;

        Ok(SpawnBuildResult {
          outcome: JobOutcome::Completed,
          spawn: Some(spawn),
        })
      }
      Err(_) if job.is_cancelled() => Ok(SpawnBuildResult {
        outcome: JobOutcome::Cancelled,
        spawn: None,
      }),
      Err(error) => Err(error),
    }
  }
}

#[cfg(test)]
mod tests;
