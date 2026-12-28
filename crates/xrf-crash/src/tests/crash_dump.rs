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

fn list_native(directory: &Path) -> Vec<&'static str> {
  ["cause", "native"]
    .into_iter()
    .filter(|name| directory.join(name).exists())
    .collect()
}

fn read_cause(name: &str, crash: DeliberateCrash) -> String {
  let directory: PathBuf = directory(name);

  CrashChild::run(&directory, CrashEnd::Crash(crash));

  assert!(is_dump(&directory.join("native").join("crash.dmp")));
  assert_eq!(
    xrf_fs::read(directory.join("context")).expect("the context"),
    vec![b'x'; CrashChild::CONTEXT_SIZE]
  );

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
fn dumps_a_program_that_asks_and_reports_no_native_crash_even_when_it_then_aborts() {
  for (name, end) in [
    ("asked", CrashEnd::Dump),
    ("panic", CrashEnd::Crash(DeliberateCrash::Panic)),
  ] {
    let directory: PathBuf = directory(name);

    CrashChild::run(&directory, end);

    assert!(is_dump(&CrashChild::get_asked_dump(&directory)), "{name}");
    assert_eq!(list_native(&directory), [] as [&str; 0], "{name}");

    let _ = xrf_fs::remove_dir_all(&directory);
  }
}

#[test]
fn ends_the_monitor_with_a_program_that_exits_well_or_gets_no_dump() {
  for (name, end) in [("exit", CrashEnd::Exit), ("failed", CrashEnd::FailedDump)] {
    let directory: PathBuf = directory(name);

    CrashChild::run(&directory, end);

    assert_eq!(list_native(&directory), [] as [&str; 0], "{name}");

    let _ = xrf_fs::remove_dir_all(&directory);
  }
}
