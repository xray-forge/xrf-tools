//! A tree's configs checked with no game: each issue a finding at the config and line that writes the value, a missing
//! reference said of the line naming it, a notice a warning that passes, and configs that do not resolve one failure.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_report::{CheckReport, Finding, Report, Status};
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;
use crate::validation::game_configs_validator::GameConfigsValidator;

/// Hands whose model the tree lacks, and an actor with no dispersion.
const SYSTEM: &str = "\
#include \"items.ltx\"

[actor]

[actor_hud_05]
visual = hands\\missing
";

/// A rifle inheriting its rate of fire, naming a hud nothing declares, and a medkit with a key not modelled.
const ITEMS: &str = "\
[wpn_base]
rpm = fast

[wpn_ak74]:wpn_base
class = WP_AK74
hud = wpn_none_hud

[medkit]
class = S_FOOD
eat_health = 0.5
eat_max_power = 0.1
";

/// Checks a tree generated as `name` holding `files`.
fn validate(name: &str, files: &[(&str, &str)]) -> XrfResult<Report> {
  let root: PathBuf = GeneratedTree::fill(&format!("game/validator-{name}"), files).expect("the tree is written");

  GameConfigsValidator::validate(&GameFileSystem::mount(&root).expect("the tree mounts"))
}

/// The check `id` of `report`.
fn check<'a>(report: &'a Report, id: &str) -> &'a CheckReport {
  report
    .checks()
    .iter()
    .find(|check| check.id().as_str() == id)
    .expect("the check ran")
}

/// Whether `check` made a finding at `subject` whose message starts as `message`.
fn has(check: &CheckReport, subject: &str, message: &str) -> bool {
  check
    .findings()
    .iter()
    .any(|finding| finding.subject() == Some(subject) && finding.message().starts_with(message))
}

#[test]
fn places_each_issue_at_the_line_that_writes_the_value() {
  let report: Report = validate(
    "issues",
    &[("configs/system.ltx", SYSTEM), ("configs/items.ltx", ITEMS)],
  )
  .expect("the configs are checked");
  let weapons: &CheckReport = check(&report, "weapons");
  let effects: &CheckReport = check(&report, "effects");

  assert_eq!(report.status(), Status::Failed);
  assert_eq!(check(&report, "configs").status(), Status::Passed);
  assert_eq!(weapons.status(), Status::Failed);
  // The rate is written by the parent, the hud named by the rifle, and the class read of a key nothing writes stands at
  // the rifle's header.
  assert!(has(weapons, "configs\\items.ltx:2", "[wpn_ak74] rpm: "), "{weapons:?}");
  assert!(
    has(
      weapons,
      "configs\\items.ltx:6",
      "[wpn_ak74] hud: names [wpn_none_hud], which no config declares"
    ),
    "{weapons:?}"
  );
  assert!(has(weapons, "configs\\items.ltx:4", "[wpn_ak74] "), "{weapons:?}");
  assert!(
    has(weapons, "configs\\system.ltx:6", "[actor_hud_05] visual: "),
    "{weapons:?}"
  );

  assert_eq!(effects.status(), Status::Passed, "a warning refuses nothing");
  assert_eq!(effects.findings().len(), 1);
  assert!(!effects.findings()[0].is_failure());
  assert!(
    has(effects, "configs\\items.ltx:11", "[medkit] eat_max_power: "),
    "{effects:?}"
  );
}

#[test]
fn reports_configs_that_do_not_resolve_as_one_failure() {
  let report: Report =
    validate("unresolved", &[("configs/system.ltx", "[a]:missing\n")]).expect("the configs are checked");
  let findings: Vec<&Finding> = report.checks().iter().flat_map(CheckReport::findings).collect();

  assert_eq!(report.status(), Status::Failed);
  assert!(findings.len() == 1 && findings[0].is_failure(), "{findings:?}");
}

#[test]
fn names_the_included_file_a_syntax_error_is_in() {
  let report: Report = validate(
    "unclosed",
    &[
      ("configs/system.ltx", "#include \"items.ltx\"\n"),
      ("configs/items.ltx", "\n[wpn_ak74\n"),
    ],
  )
  .expect("the configs are checked");
  let message: &str = report.checks()[0].findings()[0].message();

  assert!(message.contains("2:1"), "{message}");
  assert!(message.ends_with("(configs\\items.ltx)"), "{message}");
}

#[test]
fn refuses_a_tree_with_no_system_config() {
  assert!(validate("empty", &[("configs/other.ltx", "")]).is_err());
}
