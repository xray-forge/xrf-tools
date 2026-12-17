//! Covers the always-run coverage check, over installations whose declared sources partly fail to open.
//!
//! Arranged through real plans rather than a stub source, because what is under test is the record mounting keeps when
//! it tolerates a source it cannot open — and only mounting can produce that record.

use std::path::PathBuf;

use xrf_testing::GeneratedResources;

use crate::project::coverage::coverage_verifier::CoverageVerifier;
use crate::project::coverage::verify_coverage_result::GamedataCoverageVerificationResult;
use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_read_options::GamedataProjectReadOptions;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_report::GamedataVerificationReport;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;
use crate::project::gamedata_verification_type::GamedataVerificationType;

/// An installation shaped like a real one: gamedata declared beside aliases that resolve inside it, and writable state
/// directories that a copied install simply does not have yet.
const FSGAME: &str = "\
;abbreviation   = recurs| notif | root             | add
$app_data_root$ = true  | false | $fs_root$        | appdata\\
$game_data$     = true  | true  | $fs_root$        | gamedata\\
$game_meshes$   = true  | true  | $game_data$      | meshes\\
$game_textures$ = true  | true  | $game_data$      | textures\\
$level$         = false | false | $game_data$      | levels\\
$logs$          = true  | false | $app_data_root$  | logs\\
$screenshots$   = true  | false | $app_data_root$  | screenshots\\
";

fn resource(name: &str) -> PathBuf {
  GeneratedResources::create_dir(&format!("gamedata_coverage/{name}")).expect("installation root")
}

/// An installation holding the one config that makes it a project, declaring one archive alias per `broken` entry over
/// a directory whose only volume cannot be read, so each alias is planned and then fails to open.
///
/// Declared in reverse, because the engine searches the last declaration first: the sources fail in the order given.
fn installation_with_unreadable_volumes(name: &str, broken: &[(&str, &str)]) -> (PathBuf, GamedataProject) {
  let root: PathBuf = resource(name);
  let configs: PathBuf = root.join("gamedata").join("configs");
  let mut fsgame: String = String::new();

  for (alias, directory) in broken.iter().rev() {
    fsgame.push_str(&format!("{alias} = false | false | $fs_root$ | {directory}\\\n"));
    xrf_fs::create_dir_all(root.join(directory)).expect("volume directory");
    xrf_fs::write(root.join(directory).join("broken.db0"), "not a volume").expect("unreadable volume");
  }

  fsgame.push_str("$game_data$ = true | true | $fs_root$ | gamedata\\\n");

  xrf_fs::create_dir_all(&configs).expect("configs directory");
  xrf_fs::write(root.join("fsgame.ltx"), fsgame).expect("fsgame");
  xrf_fs::write(configs.join("system.ltx"), "[section]\r\nvalue = 1\r\n").expect("system.ltx");

  let project: GamedataProject = GamedataProject::open(&GamedataProjectReadOptions {
    root: root.clone(),
    ..Default::default()
  })
  .expect("the readable part of the installation opens");

  (root, project)
}

fn options(checks: Vec<GamedataVerificationType>) -> GamedataProjectVerifyOptions {
  GamedataProjectVerifyOptions {
    checks,
    ..Default::default()
  }
}

/// The three things a reader needs: the alias to find the declaration, the path to find the source, the reason to act.
#[test]
fn reports_every_unopened_source_with_its_alias_and_reason() {
  let (root, project) =
    installation_with_unreadable_volumes("unopened", &[("$arch_dir$", "db"), ("$arch_dir_patches$", "patches")]);
  let volumes: PathBuf = root.join("db");
  let patches: PathBuf = root.join("patches");

  let result = CoverageVerifier::new(&project, &options(Vec::new()))
    .verify()
    .expect("the coverage check completes");

  assert_eq!(result.get_status(), GamedataVerificationStatus::Incomplete);
  assert_eq!(
    result.get_summary(),
    "2 declared source(s) could not be opened, so no result covers them"
  );

  let findings: Vec<(Option<&str>, &str)> = result
    .get_findings()
    .iter()
    .map(|finding| (finding.subject(), finding.rule_id().as_str()))
    .collect();

  assert_eq!(
    findings,
    vec![
      (
        Some(xrf_fs::format_portable_path(&volumes).as_str()),
        "coverage.skipped-mount"
      ),
      (
        Some(xrf_fs::format_portable_path(&patches).as_str()),
        "coverage.skipped-mount"
      ),
    ]
  );

  assert!(
    result.get_findings()[0]
      .message()
      .starts_with("Declared source '$arch_dir$'"),
    "the alias names the declaration to repair, got: {}",
    result.get_findings()[0].message()
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

/// Full coverage is not a passing verdict, or a run whose selected checks judged nothing would read as success.
#[test]
fn adds_nothing_to_the_verdict_when_every_declared_source_opened() {
  let (root, project) = installation_with_unreadable_volumes("complete", &[]);

  let result = CoverageVerifier::new(&project, &options(Vec::new()))
    .verify()
    .expect("the coverage check completes");

  assert_eq!(result.get_status(), GamedataVerificationStatus::Skipped);
  assert_eq!(result.get_summary(), "Every declared source opened");
  assert!(result.get_findings().is_empty());

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

/// The point of the issue: passing checks over part of an installation must not report that the whole one passed.
#[test]
fn marks_a_run_incomplete_whose_selected_check_passed() {
  let (root, project) = installation_with_unreadable_volumes("incomplete_run", &[("$arch_dir$", "db")]);

  let report: GamedataVerificationReport = project
    .verify(&options(vec![GamedataVerificationType::Ltx]))
    .expect("verification completes");

  assert_eq!(
    report.get_status(),
    GamedataVerificationStatus::Incomplete,
    "a verification that did not inspect all intended game data cannot claim that it passed"
  );

  let checks: Vec<(GamedataVerificationType, GamedataVerificationStatus)> = report
    .get_checks()
    .iter()
    .map(|check| (check.get_verification_type(), check.get_status()))
    .collect();

  assert_eq!(
    checks,
    vec![
      (
        GamedataVerificationType::Coverage,
        GamedataVerificationStatus::Incomplete
      ),
      (
        GamedataVerificationType::Collisions,
        GamedataVerificationStatus::Skipped
      ),
      (GamedataVerificationType::Ltx, GamedataVerificationStatus::Passed),
    ],
    "coverage is judged beside the selection rather than inside it"
  );

  assert_eq!(
    report.get_failure_messages(),
    vec![String::from(
      "1 declared source(s) could not be opened, so no result covers them"
    )]
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

/// Files registered outside gamedata answer no lookup, so the run saw less than the volumes hold.
#[test]
fn marks_a_run_incomplete_whose_volumes_hold_files_outside_gamedata() {
  let outside: GamedataCoverageVerificationResult = GamedataCoverageVerificationResult {
    outside_entries_count: 3,
    ..Default::default()
  };

  assert_eq!(outside.get_status(), GamedataVerificationStatus::Incomplete);
  assert_eq!(
    outside.get_summary(),
    "3 archived file(s) register outside gamedata, so no result covers them"
  );

  let both: GamedataCoverageVerificationResult = GamedataCoverageVerificationResult {
    skipped_mounts_count: 1,
    outside_entries_count: 3,
    ..Default::default()
  };

  assert_eq!(
    both.get_summary(),
    "1 declared source(s) could not be opened and 3 archived file(s) register outside gamedata, so no result covers \
     them"
  );
}

/// An `fsgame.ltx` alias omitted while planning is not the same fact, and must not cost a healthy project its verdict.
///
/// A real installation declares some thirty-five aliases and mounts around ten: the rest resolve inside the gamedata
/// root already mounted, or name writable state a copied install has not created yet. Recording those as lost coverage
/// would leave every project permanently incomplete, which is the same as reporting nothing at all.
#[test]
fn does_not_treat_a_declared_alias_omitted_while_planning_as_lost_coverage() {
  let root: PathBuf = resource("planned_omissions");
  let configs: PathBuf = root.join("gamedata").join("configs");

  xrf_fs::create_dir_all(&configs).expect("configs directory");
  xrf_fs::create_dir_all(root.join("gamedata").join("meshes")).expect("meshes directory");
  xrf_fs::write(root.join("fsgame.ltx"), FSGAME).expect("fsgame");
  xrf_fs::write(configs.join("system.ltx"), "[section]\r\nvalue = 1\r\n").expect("system.ltx");

  let project: GamedataProject = GamedataProject::open(&GamedataProjectReadOptions {
    root: root.clone(),
    ..Default::default()
  })
  .expect("the installation opens");

  assert!(
    project.skipped_mounts().is_empty(),
    "aliases inside gamedata and absent writable state are correctly omitted, not skipped: {:?}",
    project.skipped_mounts()
  );

  let report: GamedataVerificationReport = project
    .verify(&options(vec![GamedataVerificationType::Ltx]))
    .expect("verification completes");

  assert_eq!(report.get_status(), GamedataVerificationStatus::Passed);
  assert_eq!(report.get_checks()[0].get_summary(), "Every declared source opened");

  xrf_fs::remove_dir_all(root).expect("cleanup");
}
