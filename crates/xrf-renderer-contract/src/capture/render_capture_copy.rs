use std::fmt::{Debug, Formatter, Result as FmtResult};

use xrf_error::XrfResult;

use crate::capture::render_capture::RenderCapture;

/// Frame of a viewport read back from the GPU but not yet converted.
///
/// [`Self::read`] converts it to a [`RenderCapture`] on the calling thread, which keeps that work off the render
/// thread. The GPU's copy is held until then or until the value is dropped.
pub struct RenderCaptureCopy {
  read: Box<dyn FnOnce() -> XrfResult<RenderCapture> + Send>,
}

impl RenderCaptureCopy {
  /// Creates a copy converted by `read`.
  pub fn new(read: impl FnOnce() -> XrfResult<RenderCapture> + Send + 'static) -> Self {
    Self { read: Box::new(read) }
  }

  /// Converts the frame and releases the GPU's copy; a large frame takes milliseconds.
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
