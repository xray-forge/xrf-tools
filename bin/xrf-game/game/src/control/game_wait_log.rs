use std::sync::Arc;
use std::task::Waker;

use xrf_logging::{LogWatch, LogWatches};

use crate::console::flight::game_console_flights::GameConsoleFlights;

/// The game's log as the control endpoint's waits watch it: the watches on the process's logger, and the main thread's
/// waker each one wakes as it meets its record, so a wait is answered without waiting for a frame.
#[derive(Clone, Debug)]
pub(crate) struct GameWaitLog {
  /// The watches on the process's logger.
  pub watches: Arc<LogWatches>,
  /// What each watch wakes as it meets its record.
  pub waker: Waker,
}

impl GameWaitLog {
  /// A watch for the first record from now whose message or target holds `text`, never a console line's echo: the
  /// line a wait runs with it, or any other, would meet a text it holds while telling nothing of the game.
  pub(crate) fn arm(&self, text: &str) -> LogWatch {
    self
      .watches
      .arm(text, Some(GameConsoleFlights::LINE_TARGET), self.waker.clone())
  }
}
