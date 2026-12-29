use std::io::{self, Write};
use std::thread;

use log::{LevelFilter, Log, Metadata, Record};

/// Log that prints wgpu's warnings and errors, which alone name the call that lost a device.
///
/// Each line names its thread, which the test harness names after the test it runs.
///
/// It writes to stderr itself, past the test harness: the harness drops what a passing test prints, and a device may be
/// lost in a test that passes.
pub(crate) struct TestLog;

impl TestLog {
  /// Installs the log for the process; later calls change nothing.
  pub(crate) fn install() {
    if log::set_logger(&Self).is_ok() {
      log::set_max_level(LevelFilter::Warn);
    }
  }
}

impl Log for TestLog {
  fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    metadata.target().starts_with("wgpu")
  }

  fn log(&self, record: &Record<'_>) {
    if self.enabled(record.metadata()) {
      let line: String = format!(
        "[{} {} in {}] {}\n",
        record.level(),
        record.target(),
        thread::current().name().unwrap_or("an unnamed thread"),
        record.args()
      );
      let _ = io::stderr().write_all(line.as_bytes());
    }
  }

  fn flush(&self) {}
}
