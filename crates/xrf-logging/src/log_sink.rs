use std::fs::File;
use std::io::{self, Write};

/// Log record destination: the console and, when open, the log file, written unbuffered so crashes lose nothing.
pub(crate) struct LogSink {
  file: Option<File>,
}

impl LogSink {
  /// Creates a sink writing to the console and `file`.
  pub(crate) fn new(file: Option<File>) -> Self {
    Self { file }
  }
}

impl Write for LogSink {
  fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
    // A release build has no console, so the file's write alone may fail the record.
    let _ = io::stderr().write_all(buffer);

    if let Some(file) = &mut self.file {
      file.write_all(buffer)?;
    }

    Ok(buffer.len())
  }

  fn flush(&mut self) -> io::Result<()> {
    let _ = io::stderr().flush();

    match &mut self.file {
      Some(file) => file.flush(),
      None => Ok(()),
    }
  }
}
