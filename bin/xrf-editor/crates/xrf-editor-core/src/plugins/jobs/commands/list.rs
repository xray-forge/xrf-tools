use std::sync::Arc;

use tauri::State;

use crate::jobs::{JobDescription, JobRegistry};

/// Lists every running job and the last few finished ones.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list")]
pub(crate) fn jobs_list(registry: State<'_, Arc<JobRegistry>>) -> Vec<JobDescription> {
  registry.list()
}
