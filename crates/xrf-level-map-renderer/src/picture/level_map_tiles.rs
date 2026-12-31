use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_job::{JobHandle, JobScope};
use xrf_renderer::{CaptureEvent, CaptureShot, MapAssembly};
use xrf_renderer_contract::{RenderCapture, RenderMapCapture};

/// Receives the tiles of a level map from its capture and assembles them.
pub struct LevelMapTiles<'a> {
  pub capture: &'a RenderMapCapture,
  /// Longest time without progress before the map is given up.
  pub stall: Duration,
  /// Returns why the renderer cannot draw, which the capture does not report.
  pub find_failure: &'a dyn Fn() -> Option<String>,
}

impl LevelMapTiles<'_> {
  /// Longest wait for the renderer before checking for a cancel and a failure.
  const POLL: Duration = Duration::from_millis(100);

  /// Waits for the map, transparent where no geometry covers it, and reports its `tiles` to `job`.
  ///
  /// Returns `None` when `job` was cancelled. Dropping `events` then stops the renderer.
  ///
  /// # Errors
  ///
  /// Returns the error that stopped the capture, and an internal error when the renderer fails, stops or stalls.
  pub fn receive(&self, job: &JobHandle, events: &Receiver<CaptureEvent>) -> XrfResult<Option<RgbaImage>> {
    // Entered once the renderer reports the number of tiles.
    let mut scope: Option<JobScope> = None;
    // Created at the first tile, so a capture the renderer refuses allocates nothing.
    let mut assembly: Option<MapAssembly> = None;
    let mut progressed: Instant = Instant::now();
    let mut drawn: u32 = 0;

    loop {
      if job.is_cancelled() {
        return Ok(None);
      }

      match events.recv_timeout(Self::POLL) {
        Ok(CaptureEvent::Progress { drawn: now, total }) => {
          progressed = Instant::now();
          scope
            .get_or_insert_with(|| job.enter("tiles", Some(u64::from(total))))
            .advance_by(u64::from(now.saturating_sub(drawn)));
          drawn = drawn.max(now);
        }
        Ok(CaptureEvent::Shot { shot, capture: copy }) => {
          let CaptureShot::Tile(tile) = shot else {
            return Err(XrfError::internal("A level map came back with another capture's shot"));
          };
          let read: RenderCapture = copy.read()?;

          progressed = Instant::now();
          assembly
            .get_or_insert_with(|| MapAssembly::new(self.capture.width, self.capture.height))
            .place(&tile, read)?;
        }
        Ok(CaptureEvent::Finished) => break,
        Ok(CaptureEvent::Stopped { error }) => return Err(error),
        Ok(CaptureEvent::Running) | Err(RecvTimeoutError::Timeout) => {
          if let Some(failure) = (self.find_failure)() {
            return Err(XrfError::internal(format!("The renderer draws nothing: {failure}")));
          }

          if progressed.elapsed() >= self.stall {
            return Err(XrfError::internal(format!(
              "The renderer drew nothing of the level map for {} seconds",
              self.stall.as_secs()
            )));
          }
        }
        Err(RecvTimeoutError::Disconnected) => {
          return Err(XrfError::internal(
            "The renderer stopped before the level map was read back",
          ));
        }
      }
    }

    assembly
      .map(|assembly| Some(assembly.finish()))
      .ok_or_else(|| XrfError::internal("The renderer drew no tiles of the level map"))
  }
}
