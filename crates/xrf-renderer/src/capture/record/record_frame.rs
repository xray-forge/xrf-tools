use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};

use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;

/// Recorded frame, mapped for the recorder to read on its own thread as BGRA pixels at the recording's size.
///
/// Its buffer returns to the recording's ring when it is read or dropped, so a recorder that keeps frames makes later
/// ones drop.
#[derive(Debug)]
pub struct RecordFrame {
  readback: Arc<GpuReadback>,
  rows: CopiedRows,
  /// Frame index since the first frame, in sixtieths of a second.
  pub index: u64,
  /// Time the frame was presented, which places it in a video.
  pub presented: Instant,
  /// Frames dropped so far because every buffer was in use.
  pub dropped: u64,
  is_read: bool,
}

impl RecordFrame {
  /// Interval between recorded frames, a sixtieth of a second.
  pub const INTERVAL: Duration = Duration::from_nanos(16_666_667);

  pub(crate) fn new(
    readback: Arc<GpuReadback>,
    rows: CopiedRows,
    index: u64,
    presented: Instant,
    dropped: u64,
  ) -> Self {
    Self {
      readback,
      rows,
      index,
      presented,
      dropped,
      is_read: false,
    }
  }

  /// Returns the width and height in pixels.
  pub fn get_size(&self) -> (u32, u32) {
    self.rows.get_size()
  }

  /// Reads the BGRA pixels, rows top down, and returns the buffer to the ring.
  ///
  /// # Errors
  ///
  /// Returns an error when the buffer could not be mapped.
  pub fn read(mut self) -> XrfResult<Vec<u8>> {
    self.is_read = true;
    self
      .readback
      .take(|copied| self.rows.read(copied))
      .unwrap_or_else(|| Err(XrfError::internal("A recorded frame was not back yet")))
  }
}

impl Drop for RecordFrame {
  fn drop(&mut self) {
    if !self.is_read {
      let _ = self.readback.take(|_| ());
    }
  }
}
