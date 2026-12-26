use std::io::{self, Write};
use std::sync::{Mutex, PoisonError};

use xrf_fs::File;

/// Open UI log file, written one whole record at a time.
pub(super) struct UiLogWriter {
  file: Mutex<File>,
}

impl UiLogWriter {
  /// Creates a writer to `file`.
  pub(super) fn new(file: File) -> Self {
    Self { file: Mutex::new(file) }
  }

  /// Writes `line` in a single call under the lock, so records never interleave.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub(super) fn write(&self, line: &str) -> io::Result<()> {
    self
      .file
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .write_all(line.as_bytes())
  }
}
