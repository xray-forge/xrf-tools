use std::sync::Arc;

use env_logger::Logger;
use log::{Log, Metadata, Record};

use crate::levels::log_levels::LogLevels;
use crate::tail::log_tail::LogTail;
use crate::tail::log_watches::LogWatches;

/// Process logger: levels decide, `logger` writes, and the tail and watches see each passing record.
pub(crate) struct LogTee {
  /// Record writer; passes everything, since the levels already decided.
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
