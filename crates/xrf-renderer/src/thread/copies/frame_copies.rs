use xrf_error::XrfError;
use xrf_renderer_contract::RenderViewportId;

use crate::thread::copies::capture_copy::CaptureCopy;
use crate::thread::copies::capture_retry::CaptureRetry;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::thread::copies::record_copy::RecordCopy;
use crate::thread::copies::sequence_copy::SequenceCopy;
use crate::thread::copies::shot_copy::ShotCopy;
use crate::window::window_frame::WindowFrame;

/// All copies a frame makes out of its viewports and windows: captures, capture shots, sequence frames and recording
/// frames.
pub(crate) struct FrameCopies {
  pub captures: Vec<CaptureCopy>,
  /// Captures of windows that gave no image this frame, minimised or timed out, to retry on their next present.
  pub retried: Vec<CaptureRetry>,
  pub shots: Vec<ShotCopy>,
  pub sequences: Vec<SequenceCopy>,
  pub records: Vec<RecordCopy>,
}

impl FrameCopies {
  /// Iterates over the readbacks of finished frames: screenshots, capture shots, sequence frames and recording frames,
  /// in that order.
  ///
  /// Captures are not included, since they are copied from their window's image.
  pub(crate) fn list_readbacks(&self) -> impl Iterator<Item = FrameReadback<'_>> {
    self
      .captures
      .iter()
      .filter_map(CaptureCopy::get_readback)
      .chain(self.shots.iter().map(ShotCopy::get_readback))
      .chain(self.sequences.iter().map(SequenceCopy::get_readback))
      .chain(self.records.iter().map(RecordCopy::get_readback))
  }

  /// Keeps the captures that can be copied this frame, once `windows` acquired their images, and sets the rest aside to
  /// retry.
  ///
  /// A screenshot needs no window image, only a scene drawn by its viewport (`is_drawn`), and is refused without one.
  pub(crate) fn keep_captures(&mut self, windows: &[WindowFrame], is_drawn: impl Fn(RenderViewportId) -> bool) {
    for copy in std::mem::take(&mut self.captures) {
      let viewport: RenderViewportId = copy.viewport;
      let is_kept: bool = if copy.capture.is_screenshot() {
        is_drawn(viewport)
      } else {
        windows
          .iter()
          .any(|window| window.image.is_some() && window.is_drawn(viewport))
      };

      if is_kept {
        self.captures.push(copy);
      } else if copy.capture.is_screenshot() {
        let _ = copy.reply.send(Err(XrfError::invalid(format!(
          "Viewport {} draws no scene to take a screenshot of",
          viewport.0
        ))));
      } else {
        self.retried.push(CaptureRetry {
          viewport,
          reply: copy.reply,
        });
      }
    }
  }
}
