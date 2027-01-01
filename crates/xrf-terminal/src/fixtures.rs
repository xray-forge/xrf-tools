//! Streams of the crate's tests.

use std::io::{self, ErrorKind, Write};

/// Stream that refuses every write with one error.
pub(crate) struct FailingStream(pub(crate) ErrorKind);

impl Write for FailingStream {
  fn write(&mut self, _: &[u8]) -> io::Result<usize> {
    Err(io::Error::from(self.0))
  }

  fn flush(&mut self) -> io::Result<()> {
    Err(io::Error::from(self.0))
  }
}
