use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_job::JobProgress;

use crate::jobs::JobRegistry;

/// Sends a running job's progress to this page from now on, and returns whether the job is running.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "attach")]
pub(crate) fn jobs_attach(registry: State<'_, Arc<JobRegistry>>, id: Uuid, progress: Channel<JobProgress>) -> bool {
  log::info!("Attaching to job: {id}");

  registry.attach(id, progress)
}
