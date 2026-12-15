use std::sync::Arc;
use std::task::Waker;

use xrf_logging::{LogWatch, LogWatches};

use crate::console::flight::game_console_flights::GameConsoleFlights;

/// Log watched by control waits: watches on the process logger and the main thread waker each fires on a match, so
/// waits answer without a frame.
#[derive(Clone, Debug)]
pub(crate) struct GameWaitLog {
  /// Watches on the process logger.
  pub watches: Arc<LogWatches>,
  /// Waker fired on a match.
  pub waker: Waker,
}

impl GameWaitLog {
  /// Arms a watch for the next record whose message or target contains `text`, skipping console line echoes, which
  /// would match without telling anything.
  pub(crate) fn arm(&self, text: &str) -> LogWatch {
    self
      .watches
      .arm(text, Some(GameConsoleFlights::LINE_TARGET), self.waker.clone())
  }
}
