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
use xrf_renderer::MapAssembly;

use crate::viewer::export::map::MapCaptureRequest;
use crate::viewer::{LevelViewerReport, ViewerCaptureJob};

/// Capture a level map in a viewport tile by tile and write it to a PNG file with its coverage in alpha.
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
  let MapCaptureRequest {
    viewport,
    capture,
    path,
  } = request;

  LevelViewerReport::capturing_map(&capture, viewport, &path);

  ViewerCaptureJob {
    viewport,
    path,
    job_id,
    progress,
  }
  .run::<MapAssembly>(capture, &renderer, &directories, &registry, &execution)
  .await
}
