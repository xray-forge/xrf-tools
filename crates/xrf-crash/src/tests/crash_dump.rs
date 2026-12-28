use std::path::{Path, PathBuf};

use crate::deliberate_crash::DeliberateCrash;
use crate::tests::crash_child::CrashChild;
use crate::tests::crash_end::CrashEnd;

fn directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-crash-{name}-{}", std::process::id()));

  let _ = xrf_fs::remove_dir_all(&directory);
  xrf_fs::create_dir_all(&directory).expect("the test directory is made");

  directory
}

fn is_dump(file: &Path) -> bool {
  xrf_fs::read(file).is_ok_and(|bytes| bytes.starts_with(b"MDMP") && bytes.len() > 4_096)
}

fn read_message(directory: &Path) -> String {
  xrf_fs::read_to_string(directory.join("message")).expect("the last message")
}

fn read_cause(name: &str, crash: DeliberateCrash) -> String {
  let directory: PathBuf = directory(name);

  CrashChild::run(&directory, CrashEnd::Crash(crash));

  assert!(is_dump(&CrashChild::get_dump(&directory)));
  assert_eq!(read_message(&directory), "x".repeat(CrashChild::MESSAGE_SIZE));

  let cause: String = xrf_fs::read_to_string(directory.join("cause")).expect("the cause");

  let _ = xrf_fs::remove_dir_all(&directory);

  cause
}

#[test]
fn dumps_a_write_to_unmapped_memory() {
  let cause: String = read_cause("memory", DeliberateCrash::Memory);

  assert!(
    ["access violation (0xC0000005)", "bad memory access (0x1)"].contains(&cause.as_str()),
    "{cause}"
  );
}

#[test]
fn dumps_an_abort_of_the_c_runtime() {
  let cause: String = read_cause("abort", DeliberateCrash::Abort);

  assert!(cause.starts_with("abort ("), "{cause}");
}

#[test]
fn dumps_a_stack_overflow() {
  let cause: String = read_cause("stack", DeliberateCrash::StackOverflow);

  assert!(
    ["stack overflow (0xC00000FD)", "bad memory access (0x1)"].contains(&cause.as_str()),
    "{cause}"
  );
}

#[test]
fn dumps_a_program_that_asks_and_reports_a_native_crash_only_if_it_then_aborts() {
  for (name, end, is_crash) in [
    ("asked", CrashEnd::Dump, false),
    // On Windows the abort is a fast fail, which nothing catches.
    (
      "panic",
      CrashEnd::Crash(DeliberateCrash::Panic),
      cfg!(target_os = "macos"),
    ),
  ] {
    let directory: PathBuf = directory(name);

    CrashChild::run(&directory, end);

    assert!(is_dump(&CrashChild::get_dump(&directory)), "{name}");
    assert_eq!(directory.join("cause").exists(), is_crash, "{name}");
    assert_eq!(read_message(&directory), name);

    let _ = xrf_fs::remove_dir_all(&directory);
  }
}

#[test]
fn dumps_a_crash_after_every_dump_the_program_may_ask_for() {
  let directory: PathBuf = directory("dumps");

  CrashChild::run(&directory, CrashEnd::DumpsAndCrash);

  assert!(is_dump(&CrashChild::get_dump(&directory)));
  assert!(directory.join("cause").exists(), "the last dump is the crash's");
  assert_eq!(read_message(&directory), "asked");

  let _ = xrf_fs::remove_dir_all(&directory);
}

#[test]
fn ends_the_monitor_with_a_program_that_exits_well_or_gets_no_dump() {
  for (name, end, is_failed) in [("exit", CrashEnd::Exit, false), ("failed", CrashEnd::FailedDump, true)] {
    let directory: PathBuf = directory(name);

    CrashChild::run(&directory, end);

    assert!(!directory.join("cause").exists(), "{name}");
    assert_eq!(directory.join("no-dump").exists(), is_failed, "{name}");

    let _ = xrf_fs::remove_dir_all(&directory);
  }
}

#[test]
fn lets_a_program_go_when_its_monitor_hangs() {
  let directory: PathBuf = directory("hanging");

  CrashChild::run(&directory, CrashEnd::HangingMonitor);

  let _ = xrf_fs::remove_dir_all(&directory);
}
