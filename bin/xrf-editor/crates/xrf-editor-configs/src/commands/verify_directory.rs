use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobPhase, JobRegistry, JobStart};
use xrf_job::{JobProgress, JobScope};
use xrf_ltx_project::{LtxProject, LtxProjectOptions, LtxProjectVerifyResult, LtxVerifyOptions};

use crate::ipc::configs::CONFIGS_JOB_VERIFY;
use crate::request::ConfigsVerifyRequest;

/// Verifies the LTX configs of the roots, archived ones included; only one verification runs at a time.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "verify_directory")]
pub(crate) async fn configs_verify_directory(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  request: ConfigsVerifyRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<LtxProjectVerifyResult> {
  let start: JobStart = JobStart::new(job_id, CONFIGS_JOB_VERIFY)
    .with_request(&request)
    .with_kind_exclusion()
    .with_progress(progress);

  let ConfigsVerifyRequest {
    roots,
    prefix,
    is_dltx,
    is_strict,
  } = request;

  log::info!("Verifying ltx configs in {}", roots.describe());

  registry
    .run(
      &execution,
      start,
      move |job| {
        let project: LtxProject = {
          let _preparing: JobScope = job.enter(JobPhase::PREPARE, None);

          LtxProject::open_at_roots_opt(
            &roots,
            prefix.as_deref(),
            LtxProjectOptions {
              // The project is verified once and dropped, so nothing would read a cached resolution.
              is_caching_resolutions: false,
              dialect: DltxDialect::select(is_dltx),
              is_with_schemes_check: true,
              is_strict_check: is_strict,
            },
          )?
        };

        project.verify_entries_opt(LtxVerifyOptions::default().with_job(job))
      },
      |result| result.outcome,
    )
    .await
}
