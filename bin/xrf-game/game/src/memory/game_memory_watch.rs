use std::time::{Duration, Instant};

use crate::memory::game_process_memory::GameProcessMemory;

/// The game process's memory as the readout, the graphics panel and the control's reads show it: read at most once a
/// period on the main thread as the developer layer builds, never a frame, the last read kept for every reader. A read
/// that fails is kept as none, which the readout shows as a dash, and is logged once a run.
#[derive(Debug, Default)]
pub(crate) struct GameMemoryWatch {
  /// When it was last read, none before the first.
  read_at: Option<Instant>,
  /// What the last read answered, none where it failed or before the first.
  last: Option<GameProcessMemory>,
  /// Whether a failed read was logged, so the next is not.
  is_failure_logged: bool,
}

impl GameMemoryWatch {
  /// How long after one read the next may be made.
  pub(crate) const PERIOD: Duration = Duration::from_secs(1);

  /// Reads the process's memory through `read` at `now`, where a period passed since the last read or none was made;
  /// otherwise keeps the last.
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

  /// What the last read answered, none where it failed or before the first.
  pub(crate) fn get_last(&self) -> Option<GameProcessMemory> {
    self.last
  }
}
