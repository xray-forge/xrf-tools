use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_job::{JobHandle, JobScope};
use xrf_renderer::{CaptureEvent, CaptureShot, MapAssembly};
use xrf_renderer_contract::{RenderCapture, RenderMapCapture};

/// Receives the tiles of a level map from its capture and assembles them.
pub struct LevelMapTiles;

impl LevelMapTiles {
  /// Longest wait for the renderer before checking for a cancel.
  const CANCEL_POLL: Duration = Duration::from_millis(100);

  /// Waits for the map of `capture`, transparent where no geometry covers it, and reports its `tiles` to `job`.
  ///
  /// Returns `None` when `job` was cancelled. Dropping `events` then stops the renderer.
  ///
  /// # Errors
  ///
  /// Returns the error that stopped the capture, and an internal error when the renderer stops or sends nothing for
  /// `stall`.
  pub fn receive(
    job: &JobHandle,
    events: &Receiver<CaptureEvent>,
    capture: &RenderMapCapture,
    stall: Duration,
  ) -> XrfResult<Option<RgbaImage>> {
    // Entered once the renderer reports the number of tiles.
    let mut scope: Option<JobScope> = None;
    // Created at the first tile, so a capture the renderer refuses allocates nothing.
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
            return Err(XrfError::internal("A level map came back with another capture's shot"));
          };
          let read: RenderCapture = copy.read()?;

          silent = Duration::ZERO;
          assembly
            .get_or_insert_with(|| MapAssembly::new(capture.width, capture.height))
            .place(&tile, read)?;
        }
        Ok(CaptureEvent::Finished) => break,
        Ok(CaptureEvent::Stopped { error }) => return Err(error),
        Err(RecvTimeoutError::Timeout) => {
          silent += Self::CANCEL_POLL;

          if silent >= stall {
            return Err(XrfError::internal(format!(
              "The renderer drew nothing of the level map for {} seconds",
              stall.as_secs()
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
