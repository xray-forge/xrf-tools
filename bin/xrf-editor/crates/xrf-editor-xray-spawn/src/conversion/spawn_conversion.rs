use std::sync::Arc;

use serde::Serialize;
use tauri::ipc::Channel;
use uuid::Uuid;
use xray_spawn::SpawnFile;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetWrites};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobKind, JobPhase, JobRegistry, JobResource, JobStart};
use xrf_fs::WrittenFiles;
use xrf_job::{JobHandle, JobOutcome, JobProgress};

use crate::conversion::SpawnConversionResult;
use crate::ipc::xray_spawn::{XRAY_SPAWN_JOB_PACK, XRAY_SPAWN_JOB_UNPACK};
use crate::request::SpawnConvertRequest;

/// Direction of a spawn conversion, kept in the result so it survives a window reload.
#[derive(Clone, Copy, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum SpawnConversion {
  Pack,
  Unpack,
}

impl SpawnConversion {
  /// Exclusion group both conversions share across windows.
  const LANE: &'static str = "xray-spawn.convert";

  /// Runs the conversion as a job, which holds its lane and destination until the blocking work ends.
  ///
  /// # Errors
  ///
  /// Returns an error when the job cannot start or the conversion fails.
  pub async fn run(
    self,
    execution: &ExecutionState,
    registry: &Arc<JobRegistry>,
    assets: &AssetMountState,
    request: SpawnConvertRequest,
    job_id: Uuid,
    progress: Channel<JobProgress>,
  ) -> TauriResult<SpawnConversionResult> {
    let assets: AssetMountState = assets.clone();

    registry
      .run(
        execution,
        self.start(&request, job_id, progress),
        move |job| self.convert(&request, &job, &assets),
        |result| result.outcome,
      )
      .await
  }

  /// Returns the registry entry of the job: its kind, its lane and the destination it writes.
  pub(crate) fn start(self, request: &SpawnConvertRequest, job_id: Uuid, progress: Channel<JobProgress>) -> JobStart {
    JobStart::new(job_id, self.get_job_kind())
      .with_request(request)
      .with_exclusion_group(Self::LANE)
      .with_resources(vec![match self {
        Self::Pack => JobResource::file(&request.destination),
        Self::Unpack => JobResource::tree(&request.destination),
      }])
      .with_progress(progress)
  }

  /// Converts the source and publishes the destination whole through `assets`, as a commit when mounted.
  ///
  /// The conversion can be cancelled only before it starts writing. An existing destination is refused before the
  /// source is read, unless forced.
  pub(crate) fn convert(
    self,
    request: &SpawnConvertRequest,
    job: &JobHandle,
    assets: &AssetMountState,
  ) -> TauriResult<SpawnConversionResult> {
    let mut result: SpawnConversionResult = SpawnConversionResult {
      operation: self,
      destination: request.destination.clone(),
      outcome: JobOutcome::Cancelled,
    };

    if job.is_cancelled() {
      return Ok(result);
    }

    WrittenFiles::of_path(&request.destination).ensure_free(request.is_forced)?;

    let file: SpawnFile = {
      let _reading = job.enter(JobPhase::READ, None);

      job.set_detail(Some(request.source.display().to_string()));

      match self {
        Self::Pack => SpawnFile::import_from_path(&request.source),
        Self::Unpack => SpawnFile::read_from_path(&request.source),
      }?
    };

    if job.is_cancelled() {
      return Ok(result);
    }

    // A late cancellation must not label completed output as cancelled.
    let _writing = job.enter(JobPhase::WRITE, None);

    job.set_detail(Some(request.destination.display().to_string()));

    let mut writes: AssetWrites = AssetWrites::default();

    writes.stage_written(&request.destination, |staging| match self {
      Self::Pack => file.write_to_path(&staging),
      Self::Unpack => file.export_to_path(&staging),
    })?;
    writes.publish(assets, None)?;

    result.outcome = JobOutcome::Completed;

    Ok(result)
  }

  fn get_job_kind(self) -> JobKind {
    match self {
      Self::Pack => XRAY_SPAWN_JOB_PACK,
      Self::Unpack => XRAY_SPAWN_JOB_UNPACK,
    }
  }
}

#[cfg(test)]
mod tests;
