use std::sync::Arc;

use crate::tail::log_entry::LogEntry;
use crate::tail::log_watches::LogWatches;

/// Watch armed on the process logger (`LogWatches::arm`) that keeps the first later record whose message or target
/// contains its text. Dropping it disarms it.
#[derive(Debug)]
pub struct LogWatch {
  watches: Arc<LogWatches>,
  id: u64,
}

impl LogWatch {
  /// Creates watch `id` among `watches`.
  pub(crate) fn new(watches: Arc<LogWatches>, id: u64) -> Self {
    Self { watches, id }
  }

  /// Takes the matched record, once.
  pub fn take_met(&self) -> Option<LogEntry> {
    self.watches.take_met(self.id)
  }
}

impl Drop for LogWatch {
  fn drop(&mut self) {
    self.watches.disarm(self.id);
  }
}
