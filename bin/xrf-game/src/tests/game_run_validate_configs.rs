//! How `validate-configs` prints its report and exits: each finding as a compiler writes one, each check's verdict, the
//! same as JSON, and its own exit code for configs that failed.

use std::time::Duration;

use xrf_error::XrfResult;
use xrf_report::{CheckId, CheckReport, Finding, Report, RuleId};

use crate::run::game_exit::GameExit;
use crate::run::headless::game_run_validate_configs::GameRunValidateConfigs;

/// A report of one failure placed at a line and one warning.
fn report() -> XrfResult<Report> {
  let failure: Finding = Finding::failure(
    RuleId::new("weapons.read")?,
    Some(String::from("configs\\weapons.ltx:4")),
    "[wpn_ak74] rpm: is missing",
  );
  let warning: Finding = Finding::warning(
    RuleId::new("effects.read")?,
    Some(String::from("configs\\items.ltx:9")),
    "[medkit] eat_max_power: does nothing",
  );

  Ok(Report::new(vec![
    CheckReport::judge(CheckId::new("weapons")?, Some(Duration::from_millis(14)), vec![failure]),
    CheckReport::judge(CheckId::new("effects")?, None, vec![warning]),
  ]))
}

fn write(is_json: bool) -> String {
  let mut output: Vec<u8> = Vec::new();

  GameRunValidateConfigs::write_report(&report().expect("the report"), &mut output, is_json)
    .expect("the report is written");

  String::from_utf8(output).expect("the report is text")
}

#[test]
fn writes_each_finding_at_its_line_then_each_checks_verdict() {
  assert_eq!(
    write(false),
    "\
configs\\weapons.ltx:4: failure: [wpn_ak74] rpm: is missing
configs\\items.ltx:9: warning: [medkit] eat_max_power: does nothing
weapons: failed, 1 failures, 0 warnings, 14.0ms
effects: passed, 0 failures, 1 warnings
"
  );
}

#[test]
fn writes_the_report_as_json() {
  let written: serde_json::Value = serde_json::from_str(&write(true)).expect("the report is JSON");

  assert_eq!(written["status"], "failed");
  assert_eq!(written["checks"][0]["findings"][0]["subject"], "configs\\weapons.ltx:4");
}

#[test]
fn exits_with_a_code_of_its_own_for_configs_that_failed() {
  let failed: GameExit = GameRunValidateConfigs::judge(&report().expect("the report"));
  let passed: GameExit = GameRunValidateConfigs::judge(&Report::new(vec![CheckReport::judge(
    CheckId::new("weapons").expect("an id"),
    None,
    Vec::new(),
  )]));

  assert_eq!(failed, GameExit::new(3, "the configs failed a check"));
  assert_eq!(passed, GameExit::new(0, "the configs are valid"));
}
