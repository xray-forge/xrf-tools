use std::path::{Path, PathBuf};

use serde_json::Value;
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_cli_core::command::{CommandError, CommandResult};
use xrf_testing::GeneratedTree;

use crate::verify::command::VerifyCommand;

const SCHEMAS: &str =
  "[$event]\n@kind = event\n@built_in = [hit]\n[$rule]\n@kind = rule\nevent = { reference = $event }\n";

/// Checks `definitions`, the file `rules.ltx`, against `schemas`, the file `game.schema.ltx`, in the directory
/// `name`.
fn verify(name: &str, schemas: &str, definitions: &str) -> (CommandResult, Option<Value>) {
  let root: PathBuf = GeneratedTree::fill(
    name,
    &[
      ("schemas/game.schema.ltx", schemas),
      ("definitions/story/rules.ltx", definitions),
    ],
  )
  .expect("a tree");

  run(&root.join("definitions"), &root.join("schemas"))
}

fn run(definitions: &Path, schemas: &Path) -> (CommandResult, Option<Value>) {
  run_command_with_result(
    &VerifyCommand,
    &[
      String::from("verify"),
      String::from("--silent"),
      String::from("--json"),
      definitions.display().to_string(),
      String::from("--schemas"),
      schemas.display().to_string(),
    ],
  )
}

#[test]
fn definitions_that_fit_their_schemas_pass() {
  let (verdict, result) = verify("ltx-verify-passes", SCHEMAS, "[rule.a]\nevent = hit\n");
  let result: Value = result.expect("a result");

  assert!(verdict.is_ok(), "{verdict:?}");
  assert_eq!(result["totalDefinitions"], 1);
  assert_eq!(result["totalFiles"], 1);
}

#[test]
fn a_mistake_fails_at_its_file_and_line() {
  let (verdict, result) = verify("ltx-verify-fails", SCHEMAS, "[rule.a]\nevent = hti\n");
  let finding: Value = result.expect("a result")["checks"][0]["findings"][0].clone();

  assert!(matches!(verdict, Err(CommandError::CheckFailed { .. })), "{verdict:?}");
  assert!(
    finding["subject"]
      .as_str()
      .is_some_and(|subject| subject.ends_with("rules.ltx:2")),
    "{finding}"
  );
  assert_eq!(
    finding["message"],
    "[rule.a] event: nothing declares [event.hti]; did you mean 'hit'?"
  );
}

#[test]
fn a_mistake_in_a_schema_fails_at_its_file_and_line() {
  let (verdict, result) = verify(
    "ltx-verify-schema",
    &SCHEMAS.replace("[hit]", "hit"),
    "[rule.a]\nevent = hit\n",
  );
  let findings: Value = result.expect("a result")["checks"][0]["findings"].clone();

  assert!(
    matches!(verdict, Err(CommandError::CheckFailed { findings: 1 })),
    "{verdict:?}"
  );
  assert!(
    findings[0]["subject"]
      .as_str()
      .is_some_and(|subject| subject.ends_with("game.schema.ltx:3")),
    "{findings}"
  );
  assert_eq!(findings[0]["ruleId"], "ltx.schema-file");
  assert_eq!(
    findings[0]["message"],
    "[$event] @built_in: takes a list in square brackets"
  );
}

#[test]
fn a_directory_with_nothing_to_check_or_to_check_with_is_an_error() {
  let root: PathBuf = GeneratedTree::fill(
    "ltx-verify-empty",
    &[
      ("definitions/rules.ltx", "[rule.a]\nevent = hit\n"),
      ("empty/readme.txt", ""),
      ("schemas/game.schema.ltx", SCHEMAS),
    ],
  )
  .expect("a tree");

  for (definitions, schemas) in [
    ("definitions", "empty"),
    ("empty", "schemas"),
    ("definitions", "absent"),
  ] {
    let (verdict, _) = run(&root.join(definitions), &root.join(schemas));

    assert!(
      matches!(verdict, Err(CommandError::Execution(_))),
      "{definitions} {schemas}: {verdict:?}"
    );
  }
}
