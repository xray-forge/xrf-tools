use std::io::{self, Write};
use std::sync::{Mutex, PoisonError};

use xrf_fs::File;

/// Log line destination: the console and, when open, the log file, written unbuffered so crashes lose nothing.
pub(crate) struct LogSink {
  /// Lock taken for every line, even without a file, so lines of different threads never mix.
  file: Mutex<Option<File>>,
}

impl LogSink {
  /// Creates a sink writing to the console and `file`.
  pub(crate) fn new(file: Option<File>) -> Self {
    Self { file: Mutex::new(file) }
  }

  /// Writes `line` with one write to each destination. A failed write is ignored: a release build has no console, and a
  /// logger has nowhere to report a full disk.
  pub(crate) fn write(&self, line: &str) {
    let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = io::stderr().write_all(line.as_bytes());

    if let Some(file) = file.as_mut() {
      let _ = file.write_all(line.as_bytes());
    }
  }
}
