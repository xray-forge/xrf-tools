use std::fs::File;
use std::io::{self, Write};
use std::sync::{Mutex, PoisonError};

/// Log line destination: the console and, when open, the log file, written unbuffered so crashes lose nothing.
pub(crate) struct LogSink {
  /// The lock every line is written under, with or without a file, so threads' lines never mix.
  file: Mutex<Option<File>>,
}

impl LogSink {
  /// Creates a sink writing to the console and `file`.
  pub(crate) fn new(file: Option<File>) -> Self {
    Self { file: Mutex::new(file) }
  }

  /// Writes `line`, one write to each destination. A destination that refuses it is passed over: a release build has no
  /// console, and a logger has nowhere to report a full disk.
  pub(crate) fn write(&self, line: &str) {
    let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = io::stderr().write_all(line.as_bytes());

    if let Some(file) = file.as_mut() {
      let _ = file.write_all(line.as_bytes());
    }
  }
}
