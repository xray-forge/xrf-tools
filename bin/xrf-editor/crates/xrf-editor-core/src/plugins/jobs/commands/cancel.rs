use std::sync::Arc;

use tauri::State;
use uuid::Uuid;

use crate::jobs::JobRegistry;

/// Cancels a job at its next safe boundary, and returns whether it was running.
///
/// A cancellation for a job that has not started yet is kept and applied when it starts.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "cancel")]
pub(crate) fn jobs_cancel(registry: State<'_, Arc<JobRegistry>>, id: Uuid) -> bool {
  log::info!("Cancelling job: {id}");

  registry.cancel(id)
}
