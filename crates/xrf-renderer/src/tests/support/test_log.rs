use std::cell::RefCell;
use std::io::{self, Write};
use std::thread;

use log::{Level, LevelFilter, Log, Metadata, Record};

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
///
/// It leaves out the warnings of Direct3D's debug layer that ordinary runs repeat (`is_expected`).
pub(crate) struct TestLog;

impl TestLog {
  /// Target under which wgpu logs the messages of Direct3D's debug layer.
  const DEBUG_LAYER: &'static str = "wgpu_hal::auxil::dxgi::exception";

  /// Name of the advice against write-combined uploads, given for each heap of them on WARP.
  const WRITE_COMBINE: &'static str = "WRITE_COMBINE_PERFORMANCE_WARNING";

  /// Starts of the lines that list the objects alive at exit, where the tests' shared device always is.
  const LIVE_OBJECTS: [&'static str; 2] = ["Process is terminating", "Live "];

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

  /// Returns whether `record`, saying `message`, is a warning that ordinary runs repeat and that tells of no fault.
  fn is_expected(record: &Record<'_>, message: &str) -> bool {
    record.level() == Level::Warn
      && record.target() == Self::DEBUG_LAYER
      && (message.contains(Self::WRITE_COMBINE)
        || Self::LIVE_OBJECTS
          .iter()
          .any(|start| message.trim_start().starts_with(start)))
  }
}

impl Log for TestLog {
  fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    metadata.target().starts_with("wgpu")
  }

  fn log(&self, record: &Record<'_>) {
    let message: String = record.args().to_string();

    if self.enabled(record.metadata()) && !Self::is_expected(record, &message) {
      let test: Option<String> = TEST.try_with(|test| test.borrow().clone()).ok().flatten();
      let line: String = format!(
        "[{} {} in {}] {message}\n",
        record.level(),
        record.target(),
        test.as_deref().unwrap_or("no known test"),
      );
      let _ = io::stderr().write_all(line.as_bytes());
    }
  }

  fn flush(&self) {}
}
