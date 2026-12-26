use std::io::{ErrorKind, Read};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use xrf_error::XrfResult;

/// Tail of a started game's standard error, where it says why it refused its command line.
///
/// A separate thread drains the stream to its end, so the game never blocks writing, and keeps the last
/// [`Self::MOST_BYTES`].
pub(crate) struct GameStderrTail {
  /// Tail, sent once the stream ends.
  tail: Receiver<String>,
}

impl GameStderrTail {
  /// Most bytes kept, many times the size of a refusal with its usage lines.
  pub(crate) const MOST_BYTES: usize = 4_096;

  /// Time the stream gets to end when its tail is requested; an exited game has already closed it.
  const END_WAIT: Duration = Duration::from_secs(2);

  /// Bytes read at a time.
  const CHUNK_BYTES: usize = 1_024;

  /// Drains `stream` on thread `name`, keeping its tail.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn drain(stream: impl Read + Send + 'static, name: &str) -> XrfResult<Self> {
    let (sender, tail) = mpsc::channel::<String>();

    thread::Builder::new().name(name.to_owned()).spawn(move || {
      // The send fails only when nothing waits for the tail.
      drop(sender.send(Self::keep(stream)));
    })?;

    Ok(Self { tail })
  }

  /// Returns the trimmed tail once the stream ends, without a first line that the bound cut.
  ///
  /// Returns `None` when the stream does not end within [`Self::END_WAIT`] or the tail was already taken.
  pub(crate) fn wait_tail(&self) -> Option<String> {
    self.tail.recv_timeout(Self::END_WAIT).ok()
  }

  /// Reads `stream` to its end or first error, keeping its last [`Self::MOST_BYTES`].
  fn keep(mut stream: impl Read) -> String {
    let mut kept: Vec<u8> = Vec::with_capacity(Self::MOST_BYTES + Self::CHUNK_BYTES);
    let mut chunk: Vec<u8> = vec![0; Self::CHUNK_BYTES];
    let mut is_cut: bool = false;

    loop {
      match stream.read(&mut chunk) {
        Ok(0) => break,
        Ok(read) => {
          kept.extend_from_slice(chunk.get(..read).unwrap_or_default());

          if let Some(excess) = kept.len().checked_sub(Self::MOST_BYTES).filter(|excess| *excess > 0) {
            kept.drain(..excess);
            is_cut = true;
          }
        }
        Err(error) if error.kind() == ErrorKind::Interrupted => {}
        Err(_) => break,
      }
    }

    let text: String = String::from_utf8_lossy(&kept).into_owned();
    let whole: &str = match (is_cut, text.split_once('\n')) {
      (true, Some((_, rest))) => rest,
      _ => &text,
    };

    whole.trim().to_owned()
  }
}
