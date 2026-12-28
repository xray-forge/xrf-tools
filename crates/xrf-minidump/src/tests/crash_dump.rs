use std::path::{Path, PathBuf};

use crate::crash_dump::CrashDump;
use crate::module::{DumpModule, ModuleId};
use crate::report::{CrashDumpFrame, CrashDumpReport, CrashDumpThread, SymbolsState};
use crate::symbols::SymbolDirectories;
use crate::tests::crash_child::{CrashChild, remove};
use crate::tests::dump_subject::DumpSubject;

fn decode(dump: &Path) -> CrashDumpReport {
  CrashDump::read(dump)
    .expect("the dump is read")
    .decode(&SymbolDirectories::default())
    .expect("the dump is decoded")
}

fn assert_names_the_failing_call(report: &CrashDumpReport) {
  assert!(report.threads[0].is_crashed, "{report:#?}");
  assert_eq!(report.threads.iter().filter(|thread| thread.is_crashed).count(), 1);
  assert_holds_the_failing_call(report, &report.threads[0]);
}

fn assert_holds_the_failing_call(report: &CrashDumpReport, thread: &CrashDumpThread) {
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
  let dump: PathBuf = CrashChild::dump(DumpSubject::Crashed);
  let report: CrashDumpReport = decode(&dump);

  assert_names_the_failing_call(&report);
  assert!(report.reason.is_some());

  remove(&dump);
}

#[test]
fn names_the_calls_of_a_thread_that_asked_for_the_dump() {
  let dump: PathBuf = CrashChild::dump(DumpSubject::Asking);
  let report: CrashDumpReport = decode(&dump);

  assert_names_the_failing_call(&report);
  assert_eq!(report.reason, None);

  remove(&dump);
}

#[test]
fn names_the_calls_of_a_stuck_thread_that_another_had_dumped() {
  let dump: PathBuf = CrashChild::dump(DumpSubject::Stuck);
  let report: CrashDumpReport = decode(&dump);

  assert_eq!(report.reason, None);

  if cfg!(target_os = "macos") {
    assert_eq!(report.threads[0].name.as_deref(), Some(CrashChild::THREAD));
    assert_names_the_failing_call(&report);
  } else {
    // Windows names no thread without an exception, so every one is listed.
    assert!(report.threads.iter().all(|thread| !thread.is_crashed));

    let stuck: &CrashDumpThread = report
      .threads
      .iter()
      .find(|thread| {
        thread.frames.iter().any(|frame| {
          frame
            .function
            .as_deref()
            .is_some_and(|name| name.contains("wait_for_the_dump"))
        })
      })
      .expect("the stuck thread is listed");

    assert_holds_the_failing_call(&report, stuck);
  }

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
