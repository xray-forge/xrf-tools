//! Tests what `externs export` leaves behind when publication succeeds or fails.

use std::path::{Path, PathBuf};

use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_cli_core::command::{CommandError, CommandResult};
use xrf_error::XrfResult;
use xrf_fs::StagingFaults;
use xrf_testing::GeneratedResources;

use crate::export::command::ExportCommand;

const PREVIOUS: &str = "{\n  \"exports\": { \"sentinel\": true }\n}\n";

fn create_root(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("externs-export-publication/{name}"))?;

  xrf_fs::create_dir_all(root.join("declarations"))?;
  xrf_fs::write(
    root.join("declarations/externs.ts"),
    "export {}; extern(\"callbacks.run\", (): void => {});",
  )?;
  xrf_fs::write(root.join("externs.json"), PREVIOUS)?;

  Ok(root)
}

fn export(root: &Path, options: &[&str]) -> CommandResult {
  let mut arguments: Vec<String> = vec![
    String::from("export"),
    root.join("declarations").display().to_string(),
    String::from("-d"),
    root.join("externs.json").display().to_string(),
    String::from("--json"),
  ];

  arguments.extend(options.iter().map(|it| (*it).to_owned()));

  run_command_with_result(&ExportCommand, &arguments).0
}

#[test]
fn replaces_an_artifact_a_previous_run_published() -> XrfResult {
  let root: PathBuf = create_root("replaces")?;

  export(&root, &["--force"]).expect("the artifact to be published");

  let written: String = xrf_fs::read_to_string(root.join("externs.json"))?;

  assert!(!written.contains("sentinel"), "{written}");
  assert!(written.contains("callbacks.run"), "{written}");

  Ok(())
}

#[test]
fn keeps_an_existing_artifact_unless_forced() -> XrfResult {
  let root: PathBuf = create_root("unforced")?;
  let error: String = export(&root, &[])
    .expect_err("the existing artifact to stop the run")
    .to_string();

  assert!(error.contains("already holds what this run writes"), "{error}");
  assert_eq!(xrf_fs::read_to_string(root.join("externs.json"))?, PREVIOUS);

  Ok(())
}

#[test]
fn keeps_the_previous_artifact_when_publication_fails() -> XrfResult {
  let root: PathBuf = create_root("failed")?;

  StagingFaults::fail_next_write();

  // A failed publication is the command's failure, not a verdict on the declarations.
  match export(&root, &["--force"]) {
    Err(error @ CommandError::Execution(_)) => {
      assert_eq!(error.exit_code(), 1);
      assert!(error.message().contains("externs.json"), "{error}");
    }
    other => panic!("expected an execution failure, got {other:?}"),
  }

  assert_eq!(xrf_fs::read_to_string(root.join("externs.json"))?, PREVIOUS);

  // No staged file remains.
  let mut names: Vec<String> = xrf_fs::read_dir(&root)?
    .filter_map(Result::ok)
    .map(|entry| entry.file_name().to_string_lossy().to_string())
    .collect();

  names.sort();

  assert_eq!(names, vec![String::from("declarations"), String::from("externs.json")]);

  Ok(())
}
