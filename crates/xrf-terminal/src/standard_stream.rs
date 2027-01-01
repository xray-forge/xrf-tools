use std::io::{self, ErrorKind, StderrLock, StdoutLock, Write};

/// Locked standard stream that drops what is written once its reader is gone, as `head` leaves a pipe.
///
/// Any other failed write is an error.
pub struct StandardStream<S> {
  stream: S,
}

impl StandardStream<StdoutLock<'static>> {
  /// Locks standard output.
  pub fn stdout() -> Self {
    Self::new(io::stdout().lock())
  }
}

impl StandardStream<StderrLock<'static>> {
  /// Locks standard error.
  pub fn stderr() -> Self {
    Self::new(io::stderr().lock())
  }
}

impl<S> StandardStream<S> {
  pub(crate) const fn new(stream: S) -> Self {
    Self { stream }
  }

  /// Returns `dropped` in place of the error of a closed pipe.
  fn ignore_closed_pipe<T>(written: io::Result<T>, dropped: T) -> io::Result<T> {
    match written {
      Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(dropped),
      written => written,
    }
  }
}

impl<S: Write> Write for StandardStream<S> {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    Self::ignore_closed_pipe(self.stream.write(bytes), bytes.len())
  }

  fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
    Self::ignore_closed_pipe(self.stream.write_all(bytes), ())
  }

  fn flush(&mut self) -> io::Result<()> {
    Self::ignore_closed_pipe(self.stream.flush(), ())
  }
}

#[cfg(test)]
mod tests {
  use std::io::{ErrorKind, Write};

  use super::StandardStream;
  use crate::fixtures::FailingStream;

  #[test]
  fn drops_what_is_written_into_a_closed_pipe() {
    let mut stream: StandardStream<FailingStream> = StandardStream::new(FailingStream(ErrorKind::BrokenPipe));

    assert_eq!(stream.write(b"text").expect("dropped"), 4);
    writeln!(stream, "line").expect("dropped");
    stream.flush().expect("dropped");
  }

  #[test]
  fn reports_every_other_failure() {
    let mut stream: StandardStream<FailingStream> = StandardStream::new(FailingStream(ErrorKind::StorageFull));

    for failed in [
      stream.write(b"text").map(|_| ()),
      writeln!(stream, "line"),
      stream.flush(),
    ] {
      assert_eq!(failed.expect_err("the disk is full").kind(), ErrorKind::StorageFull);
    }
  }

  #[test]
  fn passes_text_through_unchanged() {
    let mut written: Vec<u8> = Vec::new();

    writeln!(StandardStream::new(&mut written), "name \x1b]of a file").expect("written");

    assert_eq!(written, b"name \x1b]of a file\n");
  }
}
