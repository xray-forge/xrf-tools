//! A tree's configs checked with no game: each issue a finding at the config and line that writes the value, a missing
//! reference said of the line naming it, a notice a warning that passes, and configs that do not resolve one failure.
//! The definition files are checked beside them, and a start refuses on what the check fails.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_state::fixtures::combat_fixtures::RIFLE_DEFINITIONS;
use xrf_report::{CheckReport, Finding, Report, Status};
use xrf_testing::GeneratedTree;

use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::validation::game_configs_validator::GameConfigsValidator;

/// Hands whose model the tree lacks, and an actor with no dispersion.
const SYSTEM: &str = "\
#include \"items.ltx\"

[actor]

[actor_hud_05]
visual = hands\\missing
";

/// A rifle inheriting how fast it aims, naming a hud nothing declares.
const ITEMS: &str = "\
[wpn_base]
zoom_rotate_time = fast

[wpn_ak74]:wpn_base
class = WP_AK74
hud = wpn_none_hud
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
    &[
      ("configs/system.ltx", SYSTEM),
      ("configs/items.ltx", ITEMS),
      ("definitions/weapons.ltx", RIFLE_DEFINITIONS),
    ],
  )
  .expect("the configs are checked");
  let weapons: &CheckReport = check(&report, "weapons");

  assert_eq!(report.status(), Status::Failed);
  assert_eq!(check(&report, "configs").status(), Status::Passed);
  assert_eq!(weapons.status(), Status::Failed);
  // The time is written by the parent, the hud named by the rifle, and a key nothing writes is told at the rifle's
  // header.
  assert!(
    has(weapons, "configs\\items.ltx:2", "[wpn_ak74] zoom_rotate_time: "),
    "{weapons:?}"
  );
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

/// A definition of a kind nothing reads, a patch of one nothing declares, and a file beside them that is no definition
/// file.
const DEFINITIONS: [(&str, &str); 3] = [
  ("definitions/ai/base.ltx", "[schedule.patrol]\nsteps = 4\n"),
  ("definitions/weapons.ltx", "\n![weapon.wpn_ak47]\nfire.rate = 600\n"),
  ("definitions/notes.txt", "[no definition"),
];

#[test]
fn checks_the_definition_files_whether_or_not_the_configs_resolve() {
  for system in ["[a]:missing\n", ""] {
    let report: Report = validate(
      "definitions",
      &[&[("configs/system.ltx", system)], DEFINITIONS.as_slice()].concat(),
    )
    .expect("the definitions are checked");
    let definitions: &CheckReport = check(&report, "definitions");

    assert_eq!(definitions.status(), Status::Failed);
    assert_eq!(definitions.findings().len(), 2, "{definitions:?}");
    assert!(
      has(
        definitions,
        "definitions\\weapons.ltx:2",
        "[weapon.wpn_ak47]: patches nothing"
      ),
      "{definitions:?}"
    );
    assert!(
      has(
        definitions,
        "definitions\\ai\\base.ltx:1",
        "[schedule.patrol]: nothing reads"
      ),
      "{definitions:?}"
    );
  }
}

#[test]
fn warns_of_an_item_section_nothing_defines_at_its_header() {
  let configs: (&str, &str) = ("configs/system.ltx", "[actor]\n[medkit]\nclass = II_FOOD\n");
  let define = |name: &str| format!("[item.{name}]\nclass = S_FOOD\nweight = 0.1\ncost = 10\n");
  let undefined: Report = validate("undefined", &[configs]).expect("the tree is checked");
  let misspelt: Report =
    validate("misspelt", &[configs, ("definitions/items.ltx", &define("medkti"))]).expect("the tree is checked");
  let defined: Report =
    validate("defined", &[configs, ("definitions/items.ltx", &define("medkit"))]).expect("the tree is checked");

  for report in [&undefined, &misspelt] {
    let items: &CheckReport = check(report, "items");

    assert_eq!(items.status(), Status::Passed);
    assert!(
      has(items, "configs\\system.ltx:2", "[medkit]: has no item definition"),
      "{items:?}"
    );
  }

  assert!(check(&defined, "items").findings().is_empty());
}

#[test]
fn a_game_does_not_start_on_definitions_with_errors() {
  let load = |name: &str, files: &[(&str, &str)]| {
    let root: PathBuf = GeneratedTree::fill(&format!("game/definitions-{name}"), files).expect("the tree is written");

    GameDefinitionFiles::read(&GameFileSystem::mount(&root).expect("the tree mounts"), None)?.into_definitions()
  };
  let refusal: String = load("refused", &DEFINITIONS)
    .expect_err("the patch is refused")
    .to_string();

  assert!(
    refusal.contains("definitions\\weapons.ltx:2: failure: [weapon.wpn_ak47]"),
    "{refusal}"
  );
  assert!(
    !refusal.contains("schedule.patrol"),
    "a warning refuses nothing: {refusal}"
  );
  assert!(load("warned", &DEFINITIONS[..1]).is_ok());
  assert!(load("none", &[("configs/system.ltx", "")]).is_ok());
}

#[test]
fn refuses_a_tree_with_no_system_config() {
  assert!(validate("empty", &[("configs/other.ltx", "")]).is_err());
}
