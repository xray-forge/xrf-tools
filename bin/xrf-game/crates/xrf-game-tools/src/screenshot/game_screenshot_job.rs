use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use serde_json::Value;
use xrf_error::XrfResult;
use xrf_game_presentation::{GameScreenshotAnswer, GameScreenshotSaved};
use xrf_renderer_contract::{RenderCapture, RenderCaptureCopy};

use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_png::GameScreenshotPng;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;

/// Screenshot job for the writer: the renderer frame channel, name and metadata read at the request, and the reply
/// channel.
#[derive(Debug)]
pub(crate) struct GameScreenshotJob {
  /// Frame readback from the renderer; none arrives while the window draws nothing.
  pub(crate) frame: Receiver<XrfResult<RenderCaptureCopy>>,
  /// File name.
  pub(crate) name: GameScreenshotName,
  /// Picture content and game state.
  pub(crate) metadata: GameScreenshotMetadata,
  /// Request instant, from which the frame wait counts.
  pub(crate) asked: Instant,
  /// Reply channel for the written file or the reason none was.
  pub(crate) reply: Sender<GameScreenshotAnswer>,
}

impl GameScreenshotJob {
  /// Maximum wait for the frame after the request, since a minimized window draws none.
  pub(crate) const FRAME_WAIT: Duration = Duration::from_secs(10);

  /// Poll interval for game end while waiting for the frame.
  const ENDING_LOOK: Duration = Duration::from_millis(20);

  /// Waits for the frame, encodes it with the metadata and writes it into the one of `directories` its place names.
  /// Returns the file, or why none: no directory, no frame within the wait or before `ending`, a failed readback or a
  /// failed write.
  pub(crate) fn run(&self, directories: &GameScreenshotDirectories, ending: &AtomicBool) -> GameScreenshotAnswer {
    let directory: &Path = directories.get(self.name.place)?;
    let capture: RenderCapture = self
      .wait_frame(ending)?
      .and_then(RenderCaptureCopy::read)
      .map_err(|error| format!("the renderer read no frame back: {error}"))?;
    let metadata: Value = serde_json::to_value(&self.metadata)
      .map_err(|error| format!("the screenshot's metadata cannot be written: {error}"))?;
    let png: Vec<u8> = GameScreenshotPng::encode(
      &capture.pixels,
      capture.width,
      capture.height,
      &metadata,
      GameScreenshotPng::get_compression(self.name.place),
    )?;
    let path: PathBuf = self
      .name
      .write(directory, &png)
      .map_err(|error| format!("the screenshot cannot be written to '{}': {error}", directory.display()))?;

    Ok(GameScreenshotSaved {
      path,
      width_px: capture.width,
      height_px: capture.height,
      size_bytes: png.len() as u64,
      metadata,
    })
  }

  /// Returns the renderer frame answer once it comes within [`Self::FRAME_WAIT`], or why none came: timeout, game end
  /// or a dropped request. A frame that arrived while earlier jobs were written is taken whenever the writer reaches
  /// it; only its absence is judged against the wait.
  fn wait_frame(&self, ending: &AtomicBool) -> Result<XrfResult<RenderCaptureCopy>, String> {
    let deadline: Instant = self.asked + Self::FRAME_WAIT;

    loop {
      let remaining: Duration = deadline.saturating_duration_since(Instant::now());

      match self.frame.recv_timeout(Self::ENDING_LOOK.min(remaining)) {
        Ok(answer) => return Ok(answer),
        Err(RecvTimeoutError::Timeout) if ending.load(Ordering::Acquire) => {
          return Err(String::from("the game ended before the frame was drawn"));
        }
        Err(RecvTimeoutError::Timeout) if remaining.is_zero() => {
          return Err(format!(
            "the window drew no frame to take in {} s",
            Self::FRAME_WAIT.as_secs()
          ));
        }
        Err(RecvTimeoutError::Timeout) => {}
        Err(RecvTimeoutError::Disconnected) => {
          return Err(String::from("the renderer let the frame go before it drew one"));
        }
      }
    }
  }
}
