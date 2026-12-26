use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_job::JobProgress;
use xrf_translation::TranslationFormatResult;

use crate::format::{TranslationFormatGuard, TranslationsFormatRun};
use crate::ipc::translations::TRANSLATIONS_JOB_FORMAT;
use crate::project::TranslationProjects;
use crate::request::TranslationsFormatRequest;

/// Normalizes the JSON translation sources of a directory; refused while an open project overlaps the directory.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "format_project")]
pub(crate) async fn translations_format_project(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  projects: State<'_, TranslationProjects>,
  request: TranslationsFormatRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<TranslationFormatResult> {
  let start: JobStart = JobStart::new(job_id, TRANSLATIONS_JOB_FORMAT)
    .with_request(&request)
    .with_kind_exclusion()
    .with_resources(vec![JobResource::tree(&request.directory)])
    .with_progress(progress);

  let TranslationsFormatRequest {
    directory,
    line_endings,
  } = request;

  log::info!("Formatting translation sources in {}", directory.display());

  // Checked before the job exists, because this is a refusal rather than a failed run.
  TranslationFormatGuard::require_none_over(&projects, &directory)?;

  registry
    .run(
      &execution,
      start,
      move |job| TranslationsFormatRun::format(job, directory, line_endings),
      |result| result.outcome,
    )
    .await
}
