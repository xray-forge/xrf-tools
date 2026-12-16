use std::sync::{Mutex, PoisonError};

use log::{LevelFilter, Log, Metadata, Record};

/// Process logger keeping log messages for tests.
pub(crate) struct KeptLog(Mutex<Vec<String>>);

impl KeptLog {
  /// Installs the logger if needed, returning the kept messages.
  pub(crate) fn install() -> &'static Self {
    // Another test may have installed it first; either way it is this one.
    let _ = log::set_logger(&KEPT_LOG);
    log::set_max_level(LevelFilter::Info);

    &KEPT_LOG
  }

  /// Counts kept messages containing `part`.
  pub(crate) fn count(&self, part: &str) -> usize {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .filter(|message| message.contains(part))
      .count()
  }
}

impl Log for KeptLog {
  fn enabled(&self, _: &Metadata<'_>) -> bool {
    true
  }

  fn log(&self, record: &Record<'_>) {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(record.args().to_string());
  }

  fn flush(&self) {}
}

static KEPT_LOG: KeptLog = KeptLog(Mutex::new(Vec::new()));
