use std::time::{Duration, Instant};

use crate::tools::memory::game_process_memory::GameProcessMemory;

/// Process memory for the readout, graphics panel and control reads, read at most once a period on the main thread
/// during developer builds. A failed read is kept as `None`, shown as a dash and logged once per run.
#[derive(Debug, Default)]
pub(crate) struct GameMemoryWatch {
  /// Last read time; `None` before the first.
  read_at: Option<Instant>,
  /// Last read result; `None` after a failure or before the first.
  last: Option<GameProcessMemory>,
  /// Whether a failure was already logged.
  is_failure_logged: bool,
}

impl GameMemoryWatch {
  /// Minimum gap between reads.
  pub(crate) const PERIOD: Duration = Duration::from_secs(1);

  /// Reads memory through `read` at `now` when a period passed or none was made; otherwise keeps the last.
  pub(crate) fn read_if_due(&mut self, now: Instant, read: impl FnOnce() -> Result<GameProcessMemory, String>) {
    if self
      .read_at
      .is_some_and(|read_at| now.saturating_duration_since(read_at) < Self::PERIOD)
    {
      return;
    }

    self.read_at = Some(now);

    match read() {
      Ok(memory) => self.last = Some(memory),
      Err(reason) => {
        self.last = None;

        if !self.is_failure_logged {
          self.is_failure_logged = true;
          log::warn!("The process's memory could not be read, so the readouts show a dash for it: {reason}");
        }
      }
    }
  }

  /// Returns the last read; `None` after a failure or before the first.
  pub(crate) fn get_last(&self) -> Option<GameProcessMemory> {
    self.last
  }
}
