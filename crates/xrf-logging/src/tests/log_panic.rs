use std::fs::{self, File};
use std::io::BufReader;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;
use std::{hint, panic, thread};

use crate::levels::log_levels::LogLevels;
use crate::log_filter::LogFilter;
use crate::log_setup::LogSetup;
use crate::panic::log_backtrace::LogBacktrace;
use crate::panic::log_panic::LogPanic;
use crate::read::log_record::LogRecord;
use crate::read::log_records::LogRecords;
use crate::tests::panic_on_drop::PanicOnDrop;

/// Log folder the parent passes to the child test; when set, the child installs the logger and panics.
const CHILD_DIRECTORY: &str = "XRF_LOGGING_PANIC_TEST_DIRECTORY";

/// Std backtrace of a panic on a spawned thread, with the hook's capture on top.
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

/// Std full-format backtrace of a stripped release build: std frames named, own frames unknown or named by system
/// exports.
const UNRESOLVED: &str = "   0:     0x7ff6d1a21b2c - std::panicking::panic_handler
   1:     0x7ff6d1a21c00 - core::panicking::panic_fmt
   2:     0x7ff6d1a3e4f0 - _guard_xfg_dispatch_icall_nop
   3:     0x7ff6d1a3e7a0 - <unknown>
   4:     0x7ff6d1a40010 - std::sys::thread::windows::impl$0::new::thread_start
   5:     0x7ffb2c1e7374 - BaseThreadInitThunk
   6:     0x7ffb2d6dcc91 - RtlUserThreadStart";

/// Runs ignored child test `name` in its own process and log folder, and returns its log records.
fn run_child(name: &str) -> Vec<LogRecord> {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-logging-{name}-{}", std::process::id()));

  let _ = fs::remove_dir_all(&directory);

  let output: Output = Command::new(std::env::current_exe().expect("this executable"))
    .args([
      &format!("tests::log_panic::{name}"),
      "--exact",
      "--ignored",
      "--test-threads=1",
    ])
    .env(CHILD_DIRECTORY, &directory)
    .output()
    .expect("the child test runs");
  let log: PathBuf = fs::read_dir(&directory)
    .expect("the child's log folder")
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .find(|path| path.extension().is_some_and(|extension| extension == "log"))
    .unwrap_or_else(|| panic!("the child's log: {}", String::from_utf8_lossy(&output.stdout)));
  let records: Vec<LogRecord> = LogRecords::new(BufReader::new(File::open(&log).expect("opened")), 0).collect();

  let _ = fs::remove_dir_all(&directory);

  records
}

/// Installs the logger into the parent's folder, returning whether one was given.
fn install_child_logger() -> bool {
  let Some(directory) = std::env::var_os(CHILD_DIRECTORY) else {
    return false;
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

  true
}

#[test]
fn keeps_every_frame_with_its_address_where_none_is_named_as_the_programs_own_saying_why() {
  let shown: String = LogBacktrace::of_text(UNRESOLVED).to_string();
  let lines: Vec<&str> = shown.lines().collect();

  assert_eq!(
    lines[0],
    "Backtrace (no frame of the 7 named as the program's own, as in a build without symbols; every frame kept):"
  );
  assert_eq!(lines[1..], UNRESOLVED.lines().collect::<Vec<&str>>()[..]);
}

#[test]
fn keeps_a_nameless_frame_below_the_codes_own_rather_than_taking_it_for_the_systems() {
  // No frame marked as the thread's start, so the system's frames at the bottom are what the bottom cut takes.
  let written: String = format!("{WRITTEN}\n  19: <unknown>").replace("__rust_begin_short_backtrace", "begin");
  let shown: String = LogBacktrace::of_text(&written).to_string();

  assert!(shown.ends_with("  19: <unknown>"), "{shown}");
}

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
fn cuts_the_hooks_frames_above_the_panics_handling_whatever_their_names() {
  // Unix toolchains name a method of a type as `<path::Type>::method`.
  let written: &str = "   0: std::backtrace::Backtrace::force_capture
   1: <xrf_logging::panic::log_backtrace::LogBacktrace>::capture
   2: <xrf_logging::panic::log_panic::LogPanic>::capture
   3: <xrf_logging::log_setup::LogSetup>::log_panics::{closure#0}
   4: std::panicking::panic_with_hook
   5: std::panicking::panic_handler::{closure#0}
   6: std::sys::backtrace::__rust_end_short_backtrace::<std::panicking::panic_handler::{closure#0}, !>
   7: __rustc::rust_begin_unwind
   8: core::panicking::panic_fmt
   9: <xrf_game::loop::GameLoop>::step
  10: std::sys::backtrace::__rust_begin_short_backtrace::<xrf_game::loop::GameLoop, ()>
  11: __pthread_start";
  let shown: String = LogBacktrace::of_text(written).to_string();
  let lines: Vec<&str> = shown.lines().collect();

  assert_eq!(
    lines,
    [
      "Backtrace (9 frames of the panic's handling and 2 of the thread's start left out):",
      "   9: <xrf_game::loop::GameLoop>::step"
    ]
  );
}

#[test]
fn counts_a_run_of_std_frames_between_the_codes_own_and_keeps_a_lone_one() {
  let written: &str = "   0: std::panicking::panic_with_hook
   1: core::panicking::panic_fmt
   2: xrf_game::play::run
   3: xrf_game::run::closure$0
   4: core::ops::function::FnOnce::call_once
   5: std::panicking::catch_unwind::do_call
   6: std::panic::catch_unwind<xrf_game::run::closure_env$0>
   7: xrf_game::run
   8: core::ops::function::FnOnce::call_once
   9: xrf_game::main
  10: std::sys::backtrace::__rust_begin_short_backtrace<fn(), ()>
  11: main";
  let shown: String = LogBacktrace::of_text(written).to_string();
  let lines: Vec<&str> = shown.lines().collect();

  assert_eq!(
    lines,
    [
      "Backtrace (2 frames of the panic's handling and 2 of the thread's start left out):",
      "   2: xrf_game::play::run",
      "   3: xrf_game::run::closure$0",
      "      [3 std frames left out]",
      "   7: xrf_game::run",
      "   8: core::ops::function::FnOnce::call_once",
      "   9: xrf_game::main"
    ]
  );
}

#[test]
fn keeps_the_codes_own_frames_where_line_tables_name_them_bare() {
  // macOS with line tables alone names the program's functions without their paths; std's keep theirs, and the
  // program's still have their sources.
  let written: &str = "   0: std::backtrace::Backtrace::force_capture
             at /rustc/abc/library/std/src/backtrace.rs:296:9
   1: capture
             at ./src/panic/log_backtrace.rs:26:32
   2: {closure#0}
             at ./src/log_setup.rs:109:25
   3: std::panicking::panic_with_hook
             at /rustc/abc/library/std/src/panicking.rs:819:13
   4: core::panicking::panic_fmt
             at /rustc/abc/library/core/src/panicking.rs:80:14
   5: step
             at ./bin/xrf-game/src/loop.rs:7:5
   6: {closure#0}
             at ./bin/xrf-game/src/loop.rs:30:9
   7: std::sys::backtrace::__rust_begin_short_backtrace::<_, ()>
             at /rustc/abc/library/std/src/sys/backtrace.rs:160:18
   8: __pthread_start";
  let shown: String = LogBacktrace::of_text(written).to_string();
  let lines: Vec<&str> = shown.lines().collect();

  assert_eq!(
    lines[0],
    "Backtrace (5 frames of the panic's handling and 2 of the thread's start left out):"
  );
  assert_eq!(lines[1], "   5: step");
  assert_eq!(lines[3], "   6: {closure#0}");
  assert_eq!(lines.len(), 5);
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
  let records: Vec<LogRecord> = run_child("panics_with_the_logger_installed");
  let panic: &LogRecord = records
    .iter()
    .find(|record| record.get_text().starts_with(LogPanic::PREFIX))
    .expect("the panic is logged");
  let text: &str = panic.get_text();

  assert!(text.starts_with("Panicked on thread 'doomed' at "), "{text}");
  assert!(text.contains(": the reason\nBacktrace ("), "{text}");
  // The first frame shown is the panicking closure's, named by its path or, from line tables alone on macOS, placed in
  // this file.
  let first: String = text
    .split_once("left out):\n")
    .map(|(_, frames)| frames.lines().take(2).collect::<Vec<&str>>().join("\n"))
    .expect("the backtrace is cut");

  assert!(
    first.contains("panics_with_the_logger_installed") || first.contains("log_panic.rs:"),
    "the test's own frame is shown first: {text}"
  );
  assert!(
    !text.contains("std::panicking::"),
    "the panic's handling is cut: {text}"
  );
  assert!(
    !text.contains("log_backtrace.rs") && !text.contains("LogBacktrace"),
    "the logger's capture is cut: {text}"
  );
  assert!(
    !text.contains("__rust_begin_short_backtrace"),
    "the thread's start is cut: {text}"
  );
}

#[test]
fn logs_a_panic_in_a_threads_teardown_with_its_name_as_std_drops_its_handle_after_its_local_data() {
  let records: Vec<LogRecord> = run_child("panics_in_a_threads_teardown");
  let panics: Vec<&str> = records
    .iter()
    .map(LogRecord::get_text)
    .filter(|text| text.starts_with(LogPanic::PREFIX))
    .collect();

  assert_eq!(panics.len(), 2, "{panics:?}");
  assert!(
    panics[0].starts_with("Panicked on thread 'doomed' at "),
    "{}",
    panics[0]
  );
  assert!(
    panics[1].starts_with("Panicked on thread 'doomed' at "),
    "{}",
    panics[1]
  );
  assert!(panics[1].contains(": the teardown's reason\n"), "{}", panics[1]);
}

/// Child of the test above: installs the logger and panics on a named thread. Does nothing when run alone.
#[test]
#[ignore = "run by the test above as a process of its own, since a process installs one logger"]
fn panics_with_the_logger_installed() {
  if !install_child_logger() {
    return;
  }

  let joined = thread::Builder::new()
    .name(String::from("doomed"))
    .spawn(|| {
      // A closure ending in the panic leaves its return address past its own end, which Windows names as whatever
      // function the linker laid out next; a return after the panic keeps that address inside this closure.
      if hint::black_box(true) {
        panic!("the reason");
      }
    })
    .expect("spawned")
    .join();

  assert!(joined.is_err(), "the thread panicked");
}

thread_local! {
  /// Panics at thread teardown, after the logger's thread-local data is destroyed.
  static DOOMED: PanicOnDrop = const { PanicOnDrop("the teardown's reason") };
}

/// Child of the teardown test: panics once on a named thread, then again during thread-local teardown, which aborts
/// after logging. Does nothing when run alone.
#[test]
#[ignore = "run by the teardown test as a process of its own, since a process installs one logger and this one aborts"]
fn panics_in_a_threads_teardown() {
  if !install_child_logger() {
    return;
  }

  let _ = thread::Builder::new()
    .name(String::from("doomed"))
    .spawn(|| {
      DOOMED.with(|_| {});

      assert!(panic::catch_unwind(|| panic!("the first reason")).is_err());
    })
    .expect("spawned")
    .join();
}
