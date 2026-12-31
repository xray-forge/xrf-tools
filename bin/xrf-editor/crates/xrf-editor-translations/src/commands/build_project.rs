use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_fs::format_path;
use xrf_job::JobProgress;
use xrf_translation::{TranslationBuildOptions, TranslationBuildResult, TranslationBuilder};

use crate::ipc::translations::TRANSLATIONS_JOB_BUILD;
use crate::request::TranslationsBuildRequest;

/// Compiles translation sources into string tables per language; only one build runs at a time.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "build_project")]
pub(crate) async fn translations_build_project(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  request: TranslationsBuildRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<TranslationBuildResult> {
  let start: JobStart = JobStart::new(job_id, TRANSLATIONS_JOB_BUILD)
    .with_request(&request)
    .with_kind_exclusion()
    .with_resources(vec![JobResource::tree(&request.output_directory)])
    .with_progress(progress);

  // `all` is accepted, since a usual build compiles every language.
  let TranslationsBuildRequest {
    roots,
    prefix,
    language,
    output_directory,
    is_sorted,
  } = request;

  log::info!(
    "Building translations: {} root(s), '{language}', into {}",
    roots.roots.len(),
    format_path(&output_directory)
  );

  let result: TranslationBuildResult = registry
    .run(
      &execution,
      start,
      move |job| {
        TranslationBuilder::build_roots(
          &roots,
          prefix.as_deref(),
          &TranslationBuildOptions {
            job,
            is_sorted,
            listener: None,
            output_directory,
            language,
            link_policy: Default::default(),
            // The page builds into the gamedata again after every change.
            is_forced: true,
          },
        )
      },
      |result| result.outcome,
    )
    .await?;

  log::info!(
    "Built {} string table(s) from {} source(s)",
    result.files,
    result.sources
  );

  Ok(result)
}
