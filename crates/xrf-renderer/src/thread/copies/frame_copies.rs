use xrf_error::XrfError;
use xrf_renderer_contract::RenderViewportId;

use crate::thread::copies::capture_copy::CaptureCopy;
use crate::thread::copies::capture_retry::CaptureRetry;
use crate::thread::copies::readback::frame_readback::FrameReadback;
use crate::thread::copies::record_copy::RecordCopy;
use crate::thread::copies::sequence_copy::SequenceCopy;
use crate::thread::copies::shot_copy::ShotCopy;
use crate::window::window_frame::WindowFrame;

/// Everything a frame copies out of its viewports and windows: captures, shots, sequence frames and recording frames.
pub(crate) struct FrameCopies {
  pub captures: Vec<CaptureCopy>,
  /// The captures of windows that gave no image this frame, minimised or out of time, for the next they present.
  pub retried: Vec<CaptureRetry>,
  pub shots: Vec<ShotCopy>,
  pub sequences: Vec<SequenceCopy>,
  pub records: Vec<RecordCopy>,
}

impl FrameCopies {
  /// What it copies back of the viewports' finished frames: screenshots, captures' shots, sequences' frames and
  /// recordings' frames, in that order. A capture is copied out of its window's image instead.
  pub(crate) fn list_readbacks(&self) -> impl Iterator<Item = FrameReadback<'_>> {
    self
      .captures
      .iter()
      .filter_map(CaptureCopy::get_readback)
      .chain(self.shots.iter().map(ShotCopy::get_readback))
      .chain(self.sequences.iter().map(SequenceCopy::get_readback))
      .chain(self.records.iter().map(RecordCopy::get_readback))
  }

  /// Keeps the captures this frame copies out, once its `windows` took their images, and sets aside those to retry. A
  /// screenshot is drawn apart from its window, so it needs no image of it, only a scene its viewport drew
  /// (`is_drawn`), and is refused without one.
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
