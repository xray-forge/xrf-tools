use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use xrf_editor_core::TauriResult;
use xrf_editor_render::CaptureFile;
use xrf_image::RgbaImage;
use xrf_job::parallel;

/// Writes a sequence's pictures as PNG on the worker pool, a few at a time, while more frames arrive.
///
/// A fullscreen frame takes about 200 ms to encode and its flags 90 ms, longer than the next frame takes to draw. A
/// failed write is reported by a later call.
pub(crate) struct SequenceFiles {
  sender: Sender<TauriResult>,
  written: Receiver<TauriResult>,
  pending: usize,
}

impl SequenceFiles {
  /// Highest number of pictures encoded at once: four frames and their flags, about 230 MB at 3730×1930.
  const MOST_PENDING: usize = 8;

  pub(crate) fn new() -> Self {
    let (sender, written) = channel();

    Self {
      sender,
      written,
      pending: 0,
    }
  }

  /// Writes `picture` to `path` on the pool, waiting while [`Self::MOST_PENDING`] writes are in progress. `name` is
  /// used in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when an earlier picture could not be written.
  pub(crate) fn write(&mut self, picture: RgbaImage, path: PathBuf, name: &'static str) -> TauriResult {
    while self.pending >= Self::MOST_PENDING {
      self.wait_one()?;
    }

    let sender: Sender<TauriResult> = self.sender.clone();

    self.pending += 1;
    parallel::spawn(move || {
      let _ = sender.send(CaptureFile::write_png(&picture, &path, name));
    });

    Ok(())
  }

  /// Waits for every picture in progress.
  ///
  /// # Errors
  ///
  /// Returns the first picture's write error.
  pub(crate) fn finish(&mut self) -> TauriResult {
    let mut result: TauriResult = Ok(());

    while self.pending > 0 {
      result = result.and(self.wait_one());
    }

    result
  }

  fn wait_one(&mut self) -> TauriResult {
    let written: TauriResult = self
      .written
      .recv()
      .map_err(|_| String::from("A sequence's picture was lost as it was written"))?;

    self.pending -= 1;

    written
  }
}
