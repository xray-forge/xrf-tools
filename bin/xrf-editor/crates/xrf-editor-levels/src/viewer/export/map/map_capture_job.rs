use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_editor_render::{CaptureFile, CaptureOutcome, Renderer};
use xrf_job::{JobOutcome, JobProgress};
use xrf_level_map_renderer::LevelMapTiles;
use xrf_renderer::CaptureEvent;
use xrf_renderer_contract::RenderMapCapture;

use crate::ipc::levels::LEVELS_JOB_CAPTURE_MAP;
use crate::viewer::export::map::MapCaptureRequest;
use crate::viewer::{LevelViewerDirectory, LevelViewerReport};

/// Job that captures a level map tile by tile into a PNG of the screenshots directory.
pub(crate) struct MapCaptureJob {
  pub request: MapCaptureRequest,
  pub job_id: Uuid,
  pub progress: Channel<JobProgress>,
}

impl MapCaptureJob {
  /// Silence of the renderer after which the capture counts as stalled.
  const STALL: Duration = Duration::from_secs(60);

  /// Captures the map and writes it. Drawing starts only once the job is admitted, so a refused job draws nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when the path is not a screenshot's, the request describes no map, the job is refused, or the
  /// capture fails or cannot be written.
  pub(crate) async fn run(
    self,
    renderer: &Renderer,
    directories: &EditorDirectories,
    registry: &Arc<JobRegistry>,
    execution: &ExecutionState,
  ) -> TauriResult<CaptureOutcome> {
    let Self {
      request: MapCaptureRequest { viewport, map, path },
      job_id,
      progress,
    } = self;

    LevelViewerDirectory::require_screenshot(directories, &path)?;

    let capture: RenderMapCapture = map.to_capture()?;

    LevelViewerReport::capturing_map(&capture, viewport, &path);

    let start: JobStart = JobStart::new(job_id, LEVELS_JOB_CAPTURE_MAP)
      .with_request(&map)
      .with_resources(vec![JobResource::file(&path)])
      .with_progress(progress);
    let renderer: Renderer = renderer.clone();

    registry
      .run_waiting(
        execution,
        start,
        move |job| -> TauriResult<CaptureOutcome> {
          let events: Receiver<CaptureEvent> = renderer.capture_map(viewport, capture);
          let tiles: LevelMapTiles<'_> = LevelMapTiles {
            capture: &capture,
            stall: Self::STALL,
            // The viewport's page is told of a failure and shows it.
            find_failure: &|| None,
          };
          let Some(map) = tiles.receive(&job, &events)? else {
            return Ok(CaptureOutcome::cancelled());
          };

          // Encoded in full first, so a failed write leaves no partial file.
          CaptureFile::write_png(&map, &path, "level map")?;
          LevelViewerReport::captured_map(&path);

          Ok(CaptureOutcome {
            outcome: JobOutcome::Completed,
            width: map.width(),
            height: map.height(),
          })
        },
        |outcome: &CaptureOutcome| outcome.outcome,
      )
      .await
  }
}
