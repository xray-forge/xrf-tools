use std::sync::Arc;

use crate::tail::log_entry::LogEntry;
use crate::tail::log_watches::LogWatches;

/// A watch armed on the process's logger (`LogWatches::arm`): it keeps the first record logged after it was armed whose
/// message or target holds its text, for its holder to take. Dropping it disarms it.
#[derive(Debug)]
pub struct LogWatch {
  watches: Arc<LogWatches>,
  id: u64,
}

impl LogWatch {
  /// The watch `id` among `watches`.
  pub(crate) fn new(watches: Arc<LogWatches>, id: u64) -> Self {
    Self { watches, id }
  }

  /// The record it met, once it did; none before, and none after it was taken.
  pub fn take_met(&self) -> Option<LogEntry> {
    self.watches.take_met(self.id)
  }
}

impl Drop for LogWatch {
  fn drop(&mut self) {
    self.watches.disarm(self.id);
  }
}
