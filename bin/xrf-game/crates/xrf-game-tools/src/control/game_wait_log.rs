use std::sync::Arc;
use std::task::Waker;

use xrf_game_presentation::GameConsoleFlights;
use xrf_logging::{LogWatch, LogWatches};

/// Log source of control waits: a matching record wakes the main thread, so a wait is answered without a new frame.
#[derive(Clone, Debug)]
pub struct GameWaitLog {
  /// Watches on the process logger.
  pub watches: Arc<LogWatches>,
  /// Waker fired on a match.
  pub waker: Waker,
}

impl GameWaitLog {
  /// Arms a watch for the next record whose message or target contains `text`, skipping echoes of console lines.
  pub(crate) fn arm(&self, text: &str) -> LogWatch {
    self
      .watches
      .arm(text, Some(GameConsoleFlights::LINE_TARGET), self.waker.clone())
  }
}
