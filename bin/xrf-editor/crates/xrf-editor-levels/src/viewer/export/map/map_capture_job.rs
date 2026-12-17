use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use image::RgbaImage;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::directories::EditorDirectories;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_editor_render::{CaptureFile, CaptureOutcome, Renderer};
use xrf_job::{JobHandle, JobOutcome, JobProgress, JobScope};
use xrf_renderer::{CaptureEvent, CaptureShot, MapAssembly};
use xrf_renderer_contract::{RenderCapture, RenderMapCapture};

use crate::ipc::levels::LEVELS_JOB_CAPTURE_MAP;
use crate::viewer::export::map::MapCaptureRequest;
use crate::viewer::{LevelViewerDirectory, LevelViewerReport};

/// A level map captured tile by tile as a job, into a PNG of the screenshots directory.
pub(crate) struct MapCaptureJob {
  pub request: MapCaptureRequest,
  pub job_id: Uuid,
  pub progress: Channel<JobProgress>,
}

impl MapCaptureJob {
  /// How long it waits for the renderer's next word before it looks whether it was asked to stop.
  const CANCEL_POLL: Duration = Duration::from_millis(100);

  /// How long the renderer may say nothing before the capture is taken as stalled.
  const STALL: Duration = Duration::from_secs(60);

  /// Captures the map and writes it, the renderer asked only once the job is admitted, so a refused job draws nothing.
  ///
  /// # Errors
  ///
  /// Returns an error where the path is not a screenshot's, the job is refused, or the capture fails or is not written.
  pub(crate) async fn run(
    self,
    renderer: &Renderer,
    directories: &EditorDirectories,
    registry: &Arc<JobRegistry>,
    execution: &ExecutionState,
  ) -> TauriResult<CaptureOutcome> {
    let Self {
      request: MapCaptureRequest {
        viewport,
        capture,
        path,
      },
      job_id,
      progress,
    } = self;

    LevelViewerDirectory::require_screenshot(directories, &path)?;

    let start: JobStart = JobStart::new(job_id, LEVELS_JOB_CAPTURE_MAP)
      .with_request(&capture)
      .with_resources(vec![JobResource::file(&path)])
      .with_progress(progress);
    let renderer: Renderer = renderer.clone();

    registry
      .run_waiting(
        execution,
        start,
        move |job| -> TauriResult<CaptureOutcome> {
          let events: Receiver<CaptureEvent> = renderer.capture_map(viewport, capture);
          let Some(map) = Self::receive_map(&job, &events, &capture)? else {
            return Ok(CaptureOutcome::cancelled());
          };

          // Encoded whole first, so a failed write leaves no partial file.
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

  /// Receives the tiles as they come back for `job` and puts them together; none where it was cancelled, after which
  /// the caller lets `events` go and so stops the renderer.
  ///
  /// # Errors
  ///
  /// Returns an error where the renderer stops, stalls or goes, or a tile does not fit the map.
  fn receive_map(
    job: &JobHandle,
    events: &Receiver<CaptureEvent>,
    capture: &RenderMapCapture,
  ) -> TauriResult<Option<RgbaImage>> {
    // Entered once the renderer says how many tiles it planned.
    let mut scope: Option<JobScope> = None;
    // Made at the first tile, once the renderer has taken the capture, so one it refuses allocates nothing.
    let mut assembly: Option<MapAssembly> = None;
    let mut silent: Duration = Duration::ZERO;
    let mut drawn: u32 = 0;

    loop {
      if job.is_cancelled() {
        return Ok(None);
      }

      match events.recv_timeout(Self::CANCEL_POLL) {
        Ok(CaptureEvent::Progress { drawn: now, total }) => {
          silent = Duration::ZERO;
          scope
            .get_or_insert_with(|| job.enter("tiles", Some(u64::from(total))))
            .advance_by(u64::from(now.saturating_sub(drawn)));
          drawn = drawn.max(now);
        }
        Ok(CaptureEvent::Shot { shot, capture: copy }) => {
          let CaptureShot::Tile(tile) = shot else {
            return Err("A level map came back with another capture's shot".to_string());
          };
          let read: RenderCapture = copy.read()?;

          silent = Duration::ZERO;
          assembly
            .get_or_insert_with(|| MapAssembly::new(capture.width, capture.height))
            .place(&tile, read)?;
        }
        Ok(CaptureEvent::Finished) => break,
        Ok(CaptureEvent::Stopped { error }) => return Err(format!("The level map stopped: {error}")),
        Err(RecvTimeoutError::Timeout) => {
          silent += Self::CANCEL_POLL;

          if silent >= Self::STALL {
            return Err(format!(
              "The renderer drew nothing of the level map for {} seconds",
              Self::STALL.as_secs()
            ));
          }
        }
        Err(RecvTimeoutError::Disconnected) => {
          return Err("The renderer stopped before the level map was read back".to_string());
        }
      }
    }

    assembly
      .map(|assembly| Some(assembly.finish()))
      .ok_or_else(|| "The renderer drew no tiles of the level map".to_string())
  }
}
