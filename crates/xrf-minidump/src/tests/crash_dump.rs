use std::path::{Path, PathBuf};

use crate::crash_dump::CrashDump;
use crate::module::{DumpModule, ModuleId};
use crate::report::{CrashDumpFrame, CrashDumpReport, CrashDumpThread, SymbolsState};
use crate::symbols::SymbolDirectories;
use crate::tests::crash_child::{CrashChild, remove};

fn decode(dump: &Path) -> CrashDumpReport {
  CrashDump::read(dump)
    .expect("the dump is read")
    .decode(&SymbolDirectories::default())
    .expect("the dump is decoded")
}

fn assert_names_the_failing_call(report: &CrashDumpReport) {
  let thread: &CrashDumpThread = &report.threads[0];

  assert!(thread.is_crashed, "{report:#?}");
  assert_eq!(report.threads.iter().filter(|thread| thread.is_crashed).count(), 1);

  let call: &CrashDumpFrame = thread
    .frames
    .iter()
    .find(|frame| frame.function.as_deref().is_some_and(|name| name.contains("fail")))
    .unwrap_or_else(|| panic!("the stack names the failing call: {:#?}", thread.frames));

  assert!(!call.is_guessed);
  assert!(call.line.is_some());
  assert!(
    call
      .file
      .as_deref()
      .is_some_and(|file| file.ends_with("crash_child.rs")),
    "{call:?}"
  );
  assert_eq!(
    report
      .modules
      .iter()
      .find(|module| module.is_program)
      .map(|module| module.symbols),
    Some(SymbolsState::Found)
  );
}

#[test]
fn names_the_calls_of_a_thread_that_crashed() {
  let dump: PathBuf = CrashChild::dump("crashed", false);
  let report: CrashDumpReport = decode(&dump);

  assert_names_the_failing_call(&report);
  assert!(report.reason.is_some());

  remove(&dump);
}

#[test]
fn names_the_calls_of_a_thread_that_asked_for_the_dump() {
  let dump: PathBuf = CrashChild::dump("asked", true);
  let report: CrashDumpReport = decode(&dump);

  assert_names_the_failing_call(&report);
  assert_eq!(report.reason, None);

  remove(&dump);
}

#[test]
fn refuses_a_file_that_is_no_dump() {
  let file: PathBuf = std::env::temp_dir().join(format!("xrf-minidump-{}-text.dmp", std::process::id()));

  xrf_fs::write(&file, "a text file").expect("the file is written");

  assert!(CrashDump::read(&file).is_err());

  remove(&file);
}

#[test]
fn refuses_the_files_of_another_build() {
  let module: DumpModule = DumpModule {
    address: 0,
    size: 0,
    id: Some(ModuleId::new([7; 16], 1)),
    is_program: true,
    path: std::env::current_exe().expect("this executable"),
    symbols_path: None,
  };
  let found = SymbolDirectories::default().find_image(&module);

  assert!(found.is_mismatched);
  assert!(found.file.is_none());
}
