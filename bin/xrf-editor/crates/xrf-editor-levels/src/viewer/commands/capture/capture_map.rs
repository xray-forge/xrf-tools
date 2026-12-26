use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_editor_render::{CaptureOutcome, Renderer};
use xrf_job::JobProgress;

use crate::viewer::LevelViewerReport;
use crate::viewer::export::map::{MapCaptureJob, MapCaptureRequest};

/// Captures a level map in a viewport tile by tile and writes it to a PNG file, with its coverage in alpha.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "capture_map")]
pub(crate) async fn levels_capture_map(
  renderer: State<'_, Renderer>,
  directories: State<'_, EditorDirectories>,
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  request: MapCaptureRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<CaptureOutcome> {
  LevelViewerReport::capturing_map(&request.capture, request.viewport, &request.path);

  MapCaptureJob {
    request,
    job_id,
    progress,
  }
  .run(&renderer, &directories, &registry, &execution)
  .await
}
