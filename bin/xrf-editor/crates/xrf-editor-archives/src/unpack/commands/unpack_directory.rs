use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_archive::ArchiveProject;
use xrf_archive_pack::{ArchiveExtractOptions, ArchiveUnpackResult, ArchiveUnpacker};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_fs::format_path;
use xrf_job::JobProgress;

use crate::ipc::archives::ARCHIVES_JOB_UNPACK;
use crate::unpack::ArchivesUnpackRequest;

/// Unpack every archive of a directory into a destination tree, reporting progress and stopping on request; refused
/// before writing where a file it writes is already there, unless forced.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "unpack_directory")]
pub(crate) async fn archives_unpack_directory(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  request: ArchivesUnpackRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<ArchiveUnpackResult> {
  let start: JobStart = JobStart::new(job_id, ARCHIVES_JOB_UNPACK)
    .with_request(&request)
    .with_kind_exclusion()
    .with_resources(vec![JobResource::tree(&request.destination)])
    .with_progress(progress);

  let ArchivesUnpackRequest {
    from: source,
    destination,
    is_forced,
  } = request;

  log::info!(
    "Unpacking archive: {} -> {}",
    format_path(&source),
    format_path(&destination)
  );

  registry
    .run(
      &execution,
      start,
      move |job| {
        let project: ArchiveProject = ArchiveProject::new(&source)?;

        ArchiveUnpacker::unpack_opt(
          &project,
          &destination,
          ArchiveExtractOptions::default().with_job(job).with_forced(is_forced),
        )
      },
      |result| result.outcome,
    )
    .await
}
