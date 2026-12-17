use std::fmt::{Debug, Formatter, Result as FmtResult};

use xrf_error::XrfResult;

use crate::capture::render_capture::RenderCapture;

/// A viewport's frame read back and not yet converted: its pixels lie as the GPU copied them until [`Self::read`] makes
/// them a [`RenderCapture`] on the thread that calls it, so the renderer's own thread never spends a frame's time on it.
///
/// It holds the GPU's copy until read or dropped.
pub struct RenderCaptureCopy {
  read: Box<dyn FnOnce() -> XrfResult<RenderCapture> + Send>,
}

impl RenderCaptureCopy {
  /// Creates a copy converted by `read`.
  pub fn new(read: impl FnOnce() -> XrfResult<RenderCapture> + Send + 'static) -> Self {
    Self { read: Box::new(read) }
  }

  /// Converts the frame, taking milliseconds for a large one, and lets the GPU's copy go.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU's copy could not be read.
  pub fn read(self) -> XrfResult<RenderCapture> {
    (self.read)()
  }
}

impl Debug for RenderCaptureCopy {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.debug_struct("RenderCaptureCopy").finish_non_exhaustive()
  }
}
