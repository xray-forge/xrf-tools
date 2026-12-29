use std::cell::RefCell;
use std::io::{self, Write};
use std::thread;

use log::{LevelFilter, Log, Metadata, Record};

thread_local! {
  /// Test that runs on this thread, once it has asked for a GPU context.
  static TEST: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Log that prints wgpu's warnings and errors, which alone name the call that lost a device.
///
/// Each line names the test on its thread. The name is noted beforehand (`note_test`), never asked of the thread as a
/// line is written: Direct3D's debug layer still reports as the process exits, when asking for the thread panics.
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

  /// Notes the test that runs on this thread, after which the test harness names the thread.
  pub(crate) fn note_test() {
    TEST.set(thread::current().name().map(str::to_owned));
  }
}

impl Log for TestLog {
  fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    metadata.target().starts_with("wgpu")
  }

  fn log(&self, record: &Record<'_>) {
    if self.enabled(record.metadata()) {
      let test: Option<String> = TEST.try_with(|test| test.borrow().clone()).ok().flatten();
      let line: String = format!(
        "[{} {} in {}] {}\n",
        record.level(),
        record.target(),
        test.as_deref().unwrap_or("no known test"),
        record.args()
      );
      let _ = io::stderr().write_all(line.as_bytes());
    }
  }

  fn flush(&self) {}
}
