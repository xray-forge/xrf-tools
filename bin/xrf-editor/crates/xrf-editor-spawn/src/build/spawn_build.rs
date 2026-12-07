use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::jobs::{JobResource, JobStart};
use xrf_error::XrfResult;
use xrf_job::{JobHandle, JobOutcome, JobProgress};
use xrf_ltx::LtxDialect;
use xrf_spawn_builder::{GameSpawnGamedata, GameSpawnRequest};

use crate::build::SpawnBuildResult;
use crate::build::spawn_staged_writer::SpawnStagedWriter;
use crate::ipc::spawn::SPAWN_JOB_BUILD;

/// A game spawn build as a job, as `spawn build` runs it: one at a time, holding the spawn file it writes, cancellable
/// between stages but not once it writes.
pub(crate) struct SpawnBuild;

impl SpawnBuild {
  /// The job's registry entry: its kind, run one at a time, and the spawn file it holds.
  pub(crate) fn start(request: &GameSpawnRequest, job_id: Uuid, progress: Channel<JobProgress>) -> JobStart {
    JobStart::new(job_id, SPAWN_JOB_BUILD)
      .with_request(request)
      .with_kind_exclusion()
      .with_resources(vec![JobResource::file(request.get_spawn_path())])
      .with_progress(progress)
  }

  /// Builds the spawn on the job's thread, reading the game's configs under `dialect`, and publishes it through
  /// `assets`, so an open level and the shared cache read the new file; a build that fails after a cancel ends as
  /// cancelled, nothing written.
  ///
  /// # Errors
  ///
  /// Returns the [`GameSpawnGamedata::build_into`] error where the job was not cancelled, or the publish's.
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
