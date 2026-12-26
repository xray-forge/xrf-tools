use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_archive_pack::{ArchiveExtractDirectoryResult, ArchiveExtractOptions};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_editor_core::session::SessionSnapshot;
use xrf_job::JobProgress;

use crate::browse::{ArchiveSubject, ArchiveSubjects, ArchivesExtractRequest};
use crate::ipc::archives::ARCHIVES_JOB_EXTRACT;

/// Extracts every file under one directory of the open subject as a job. Refuses to overwrite existing files unless
/// forced, before it writes anything.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "extract_directory")]
pub(crate) async fn archives_extract_directory(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  subjects: State<'_, ArchiveSubjects>,
  request: ArchivesExtractRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<ArchiveExtractDirectoryResult> {
  let start: JobStart = JobStart::new(job_id, ARCHIVES_JOB_EXTRACT)
    .with_request(&request)
    .with_kind_exclusion()
    .with_resources(vec![JobResource::tree(&request.destination)])
    .with_progress(progress);

  let ArchivesExtractRequest {
    session_id,
    prefix,
    destination,
    is_forced,
  } = request;

  log::info!("Extracting directory '{prefix}' to '{}'", destination.display());

  // Before the job registers, so a closed subject never shows as a failed job.
  let subject: Arc<SessionSnapshot<ArchiveSubject>> = subjects.require(session_id)?;

  // An empty prefix extracts the whole tree.
  registry
    .run(
      &execution,
      start,
      move |job| {
        subject.extract_directory(
          &prefix,
          &destination,
          ArchiveExtractOptions::default().with_job(job).with_forced(is_forced),
        )
      },
      |result| result.outcome,
    )
    .await
}
