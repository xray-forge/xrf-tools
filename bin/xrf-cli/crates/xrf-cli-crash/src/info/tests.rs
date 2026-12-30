//! Tests what `crash info` refuses.

use std::path::{Path, PathBuf};

use xrf_cli_core::command::command_testing::run_command;
use xrf_testing::GeneratedResources;

use crate::info::InfoCommand;

fn refusal(path: &Path, symbols: Option<&str>) -> String {
  let mut command: Vec<String> = vec![String::from("info"), path.display().to_string()];

  if let Some(symbols) = symbols {
    command.extend([String::from("--symbols"), String::from(symbols)]);
  }

  run_command(&InfoCommand, &command)
    .expect_err("the command refuses its input")
    .to_string()
}

#[test]
fn refuses_a_report_without_a_dump() {
  let report: PathBuf = GeneratedResources::write("crash_info/no_dump/report.txt", "a report").expect("the report");
  let refusal: String = refusal(report.parent().expect("the report's directory"), None);

  assert!(refusal.contains("holds no crash.dmp"), "{refusal}");
}

#[test]
fn refuses_a_file_that_is_no_dump() {
  let dump: PathBuf = GeneratedResources::write("crash_info/text/crash.dmp", "a text file").expect("the file");

  for path in [dump.as_path(), dump.parent().expect("the file's directory")] {
    let refusal: String = refusal(path, None);

    assert!(refusal.contains("is no minidump"), "{refusal}");
  }
}

#[test]
fn refuses_a_symbols_directory_that_does_not_exist() {
  let dump: PathBuf = GeneratedResources::write("crash_info/symbols/crash.dmp", "a text file").expect("the file");
  let refusal: String = refusal(&dump, Some("no-such-directory"));

  assert!(refusal.contains("the symbols directory"), "{refusal}");
}
