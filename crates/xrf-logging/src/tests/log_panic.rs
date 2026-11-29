use std::fs::{self, File};
use std::io::BufReader;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;
use std::thread;

use crate::levels::log_levels::LogLevels;
use crate::log_filter::LogFilter;
use crate::log_setup::LogSetup;
use crate::panic::log_backtrace::LogBacktrace;
use crate::panic::log_panic::LogPanic;
use crate::read::log_record::LogRecord;
use crate::read::log_records::LogRecords;

/// Where the child test makes its log, given by the parent: set, the child installs the logger and panics.
const CHILD_DIRECTORY: &str = "XRF_LOGGING_PANIC_TEST_DIRECTORY";

/// A backtrace as std writes one for a panic on a spawned thread, the hook's capture on top.
const WRITTEN: &str = "   0: std::backtrace_rs::backtrace::win64::trace
             at /rustc/abc/library/std/src/../../backtrace/src/backtrace/win64.rs:85
   1: std::backtrace::Backtrace::force_capture
             at /rustc/abc/library/std/src/backtrace.rs:312
   2: xrf_logging::panic::log_backtrace::LogBacktrace::capture
             at .\\crates\\xrf-logging\\src\\panic\\log_backtrace.rs:24
   3: xrf_logging::log_setup::LogSetup::log_panics::closure$0
             at .\\crates\\xrf-logging\\src\\log_setup.rs:104
   4: alloc::boxed::impl$30::call
   5: std::panicking::rust_panic_with_hook
   6: std::panicking::begin_panic_handler::closure$0
   7: std::sys::backtrace::__rust_end_short_backtrace<std::panicking::begin_panic_handler::closure_env$0,never$>
   8: std::panicking::begin_panic_handler
   9: core::panicking::panic_fmt
  10: core::result::unwrap_failed
  11: core::result::Result<u32,xrf_error::XrfError>::expect
  12: xrf_game::console::commands::GameDoomCommands::run
             at .\\bin\\xrf-game\\game\\src\\doom.rs:12
      xrf_game::console::commands::GameDoomCommands::run::inlined
             at .\\bin\\xrf-game\\game\\src\\doom.rs:30
  13: xrf_game::loop::step
             at .\\bin\\xrf-game\\game\\src\\loop.rs:7
  14: core::ops::function::FnOnce::call_once<xrf_game::loop::step,tuple$<> >
  15: std::sys::backtrace::__rust_begin_short_backtrace<xrf_game::loop::step,tuple$<> >
  16: std::thread::lifecycle::spawn_unchecked::closure$1::closure$0<xrf_game::loop::step,tuple$<> >
  17: BaseThreadInitThunk
  18: RtlUserThreadStart";

#[test]
fn cuts_the_frames_handling_the_panic_and_starting_the_thread_and_keeps_the_codes_own() {
  let shown: String = LogBacktrace::of_text(WRITTEN).to_string();
  let lines: Vec<&str> = shown.lines().collect();

  assert_eq!(
    lines[0],
    "Backtrace (12 frames of the panic's handling and 5 of the thread's start left out):"
  );
  assert_eq!(lines[1], "  12: xrf_game::console::commands::GameDoomCommands::run");
  assert_eq!(
    lines[3],
    "      xrf_game::console::commands::GameDoomCommands::run::inlined"
  );
  assert_eq!(lines[5], "  13: xrf_game::loop::step");
  assert_eq!(lines.len(), 7);
}

#[test]
fn says_why_where_std_captured_no_frame() {
  assert_eq!(
    LogBacktrace::of_text("unsupported backtrace").to_string(),
    "No backtrace: unsupported backtrace"
  );
}

#[test]
fn logs_a_panic_with_its_threads_name_and_backtrace_flushed_before_the_process_ends() {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-logging-panic-{}", std::process::id()));

  let _ = fs::remove_dir_all(&directory);

  let output: Output = Command::new(std::env::current_exe().expect("this executable"))
    .args([
      "tests::log_panic::panics_with_the_logger_installed",
      "--exact",
      "--ignored",
      "--test-threads=1",
    ])
    .env(CHILD_DIRECTORY, &directory)
    .output()
    .expect("the child test runs");

  assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));

  let log: PathBuf = fs::read_dir(&directory)
    .expect("the child's log folder")
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .find(|path| path.extension().is_some_and(|extension| extension == "log"))
    .expect("the child's log");
  let records: Vec<LogRecord> = LogRecords::new(BufReader::new(File::open(&log).expect("opened")), 0).collect();
  let panic: &LogRecord = records
    .iter()
    .find(|record| record.get_text().starts_with(LogPanic::PREFIX))
    .expect("the panic is logged");
  let text: &str = panic.get_text();

  assert!(text.starts_with("Panicked on thread 'doomed' at "), "{text}");
  assert!(text.contains(": the reason\nBacktrace ("), "{text}");
  assert!(
    text.contains("panics_with_the_logger_installed"),
    "the test's own frame is shown: {text}"
  );
  assert!(
    !text.contains("std::panicking::"),
    "the panic's handling is cut: {text}"
  );
  assert!(
    !text.contains("__rust_begin_short_backtrace"),
    "the thread's start is cut: {text}"
  );

  let _ = fs::remove_dir_all(&directory);
}

/// The child the test above runs: installs the process's logger into the folder it is given and panics on a named
/// thread. Run alone it finds no folder and does nothing.
#[test]
#[ignore = "run by the test above as a process of its own, since a process installs one logger"]
fn panics_with_the_logger_installed() {
  let Some(directory) = std::env::var_os(CHILD_DIRECTORY) else {
    return;
  };

  LogSetup {
    application: "xrf-logging-test",
    version: String::from("0"),
    directories: vec![PathBuf::from(directory)],
    levels: Arc::new(LogLevels::new(LogFilter::from_directives("info"))),
    tail: None,
    watches: None,
  }
  .install()
  .expect("the log opens");

  let joined = thread::Builder::new()
    .name(String::from("doomed"))
    .spawn(|| panic!("the reason"))
    .expect("spawned")
    .join();

  assert!(joined.is_err(), "the thread panicked");
}
