use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use serde_json::Value;
use xrf_error::XrfResult;
use xrf_renderer::RenderCapture;

use crate::screenshot::file::game_screenshot_folders::GameScreenshotFolders;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_png::GameScreenshotPng;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;

/// One screenshot the writer is handed: the frame the renderer answers on, the name and metadata read as it was asked,
/// and where what it came to is answered.
#[derive(Debug)]
pub(crate) struct GameScreenshotJob {
  /// The frame read back, as the renderer answers it; none comes while the window draws nothing.
  pub frame: Receiver<XrfResult<RenderCapture>>,
  /// What its file is named by.
  pub name: GameScreenshotName,
  /// What it shows and where the game stood.
  pub metadata: GameScreenshotMetadata,
  /// When it was asked, which its wait for the frame counts from.
  pub asked: Instant,
  /// Where the file written, or why none was, is answered.
  pub reply: Sender<GameScreenshotAnswer>,
}

impl GameScreenshotJob {
  /// How long after it is asked a shot waits for its frame: a minimised window draws none.
  pub(crate) const FRAME_WAIT: Duration = Duration::from_secs(10);

  /// How often a wait for the frame looks whether the game is ending.
  const ENDING_LOOK: Duration = Duration::from_millis(20);

  /// Waits for the frame, encodes it with the metadata and writes it into its place's folder of `folders`, answering
  /// the file written, or why none was: no folder, no frame within its wait or before the game ended (`ending`), a
  /// frame the renderer could not read back, or a file that could not be written.
  pub(crate) fn run(&self, folders: &GameScreenshotFolders, ending: &AtomicBool) -> GameScreenshotAnswer {
    let folder: &Path = folders.get(self.name.place)?;
    let capture: RenderCapture = self
      .wait_frame(ending)?
      .map_err(|error| format!("the renderer read no frame back: {error}"))?;
    let metadata: Value = serde_json::to_value(&self.metadata)
      .map_err(|error| format!("the screenshot's metadata cannot be written: {error}"))?;
    let png: Vec<u8> = GameScreenshotPng::encode(
      &capture.pixels,
      capture.width,
      capture.height,
      &metadata,
      self.name.place.get_compression(),
    )?;
    let path: PathBuf = self
      .name
      .write(folder, &png)
      .map_err(|error| format!("the screenshot cannot be written to '{}': {error}", folder.display()))?;

    Ok(GameScreenshotSaved {
      path,
      width_px: capture.width,
      height_px: capture.height,
      size_bytes: png.len() as u64,
      metadata,
    })
  }

  /// The renderer's answer for the frame, once it comes within [`Self::FRAME_WAIT`] of the ask; why none came
  /// otherwise: the wait ran out, the game ended first, or the renderer let the ask go. A frame that came while the
  /// jobs before it were written is taken whenever the writer reaches it, however long that took: only its absence is
  /// judged against the wait.
  fn wait_frame(&self, ending: &AtomicBool) -> Result<XrfResult<RenderCapture>, String> {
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
