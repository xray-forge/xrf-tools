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

/// Screenshot for the writer thread: the renderer's frame to come, and the name and metadata read at the request.
#[derive(Debug)]
pub(crate) struct GameScreenshotJob {
  /// Receives the frame read back by the renderer; none arrives while the window draws nothing.
  pub(crate) frame: Receiver<XrfResult<RenderCaptureCopy>>,
  /// File name.
  pub(crate) name: GameScreenshotName,
  /// Metadata read at the request.
  pub(crate) metadata: GameScreenshotMetadata,
  /// Time of the request, from which the frame wait counts.
  pub(crate) asked: Instant,
  /// Reply channel for the written file or the reason there is none.
  pub(crate) reply: Sender<GameScreenshotAnswer>,
}

impl GameScreenshotJob {
  /// Longest wait for the frame after the request, because a minimised window draws none.
  pub(crate) const FRAME_WAIT: Duration = Duration::from_secs(10);

  /// Interval at which the frame wait checks whether the game is ending.
  const ENDING_LOOK: Duration = Duration::from_millis(20);

  /// Waits for the frame, encodes it with the metadata and writes it into the directory of its place.
  ///
  /// Returns the reason when there is no directory, no frame in time or before `ending`, a failed readback or a failed
  /// write.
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

  /// Waits for the renderer's frame until [`Self::FRAME_WAIT`] after the request.
  ///
  /// A frame that already arrived is taken even past the wait, because earlier jobs may have delayed this one.
  ///
  /// # Errors
  ///
  /// Returns the reason when the wait ran out, the game is ending or the renderer dropped the request.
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
