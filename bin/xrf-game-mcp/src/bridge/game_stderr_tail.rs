use std::io::{ErrorKind, Read};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use xrf_error::XrfResult;

/// The end of a bridge-started game's standard error, where it says why it refused its command line: drained on a
/// thread of its own to the stream's end, so the game never blocks writing it, keeping at most [`Self::MOST_BYTES`] of
/// what it last wrote.
pub(crate) struct GameStderrTail {
  /// The tail kept, sent once the stream ends.
  tail: Receiver<String>,
}

impl GameStderrTail {
  /// Most bytes kept of the stream's end: a refusal with clap's usage lines fits many times over.
  pub(crate) const MOST_BYTES: usize = 4_096;

  /// Time the stream gets to end once asked for its tail; a game that exited closed it already.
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
      // The receiver gone is a game no one asks why it exited.
      drop(sender.send(Self::keep(stream)));
    })?;

    Ok(Self { tail })
  }

  /// Returns the tail once the stream ended, as the game wrote it with its ends trimmed, its first line left out where
  /// the bound cut it; `None` when the stream did not end within [`Self::END_WAIT`] or was asked for already.
  pub(crate) fn wait_tail(&self) -> Option<String> {
    self.tail.recv_timeout(Self::END_WAIT).ok()
  }

  /// Reads `stream` to its end, keeping its last [`Self::MOST_BYTES`]; a read error ends it as its end does.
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
