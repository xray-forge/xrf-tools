use std::sync::Arc;

use env_logger::Logger;
use log::{Log, Metadata, Record};

use crate::levels::log_levels::LogLevels;
use crate::tail::log_tail::LogTail;
use crate::tail::log_watches::LogWatches;

/// The process's logger: its levels decide which records pass, `logger` writes each that does, the tail, where the
/// application has one, keeps it too, and the watches armed, where it has them, are shown it.
pub(crate) struct LogTee {
  /// Lays records out and writes them; it lets every record through, its levels having decided.
  pub(crate) logger: Logger,
  pub(crate) levels: Arc<LogLevels>,
  pub(crate) tail: Option<Arc<LogTail>>,
  pub(crate) watches: Option<Arc<LogWatches>>,
}

impl Log for LogTee {
  fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    self.levels.enabled(metadata)
  }

  fn log(&self, record: &Record<'_>) {
    if self.levels.matches(record) {
      self.logger.log(record);

      if let Some(tail) = &self.tail {
        tail.keep(record);
      }

      if let Some(watches) = &self.watches {
        watches.see(record);
      }
    }
  }

  fn flush(&self) {
    self.logger.flush();
  }
}
