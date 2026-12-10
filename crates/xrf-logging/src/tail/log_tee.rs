use std::sync::Arc;
use std::time::SystemTime;

use log::{Log, Metadata, Record};

use crate::levels::log_levels::LogLevels;
use crate::line::log_layout::LogLayout;
use crate::line::log_timestamp::LogTimestamp;
use crate::log_sink::LogSink;
use crate::tail::log_tail::LogTail;
use crate::tail::log_watches::LogWatches;

/// Process logger: levels decide, `sink` writes, and the tail and watches see each passing record.
pub(crate) struct LogTee {
  pub(crate) levels: Arc<LogLevels>,
  pub(crate) sink: LogSink,
  pub(crate) tail: Option<Arc<LogTail>>,
  pub(crate) watches: Option<Arc<LogWatches>>,
}

impl Log for LogTee {
  fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    self.levels.enabled(metadata)
  }

  fn log(&self, record: &Record<'_>) {
    if !self.levels.matches(record) {
      return;
    }

    // Laid out before the sink is locked, as a message that logs comes back here.
    self.sink.write(&LogLayout::format_line(
      record,
      &LogTimestamp::of_system_time(SystemTime::now()),
    ));

    if let Some(tail) = &self.tail {
      tail.keep(record);
    }

    if let Some(watches) = &self.watches {
      watches.see(record);
    }
  }

  /// Nothing waits: the sink writes each line as it comes.
  fn flush(&self) {}
}
