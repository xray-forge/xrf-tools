//! Tests how many times a verification reads the config tree.

use std::path::PathBuf;

use xrf_ltx_project::LtxReadCountersSnapshot;
use xrf_testing::GeneratedResources;

use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_read_options::GamedataProjectReadOptions;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_type::GamedataVerificationType;

const FSGAME: &str = "\
;abbreviation   = recurs| notif | root      | add
$game_data$     = true  | true  | $fs_root$ | gamedata\\
";

const SYSTEM: &str = "#include \"weapons.ltx\"\n\n[system]\nversion = 1\n";

const WEAPONS: &str = "[wpn_base]\ncost = 1000\n";

fn install(name: &str) -> PathBuf {
  let root: PathBuf =
    GeneratedResources::create_dir(&format!("gamedata_config_reads/{name}")).expect("installation root");
  let configs: PathBuf = root.join("gamedata").join("configs");

  xrf_fs::create_dir_all(&configs).expect("configs directory");
  xrf_fs::write(root.join("fsgame.ltx"), FSGAME).expect("fsgame written");
  xrf_fs::write(configs.join("system.ltx"), SYSTEM).expect("system.ltx written");
  xrf_fs::write(configs.join("weapons.ltx"), WEAPONS).expect("weapons.ltx written");

  root
}

fn open(root: PathBuf) -> GamedataProject {
  GamedataProject::open(&GamedataProjectReadOptions {
    root,
    ..Default::default()
  })
  .expect("installation opens")
}

fn verify(project: &GamedataProject, checks: Vec<GamedataVerificationType>) {
  project
    .verify(&GamedataProjectVerifyOptions {
      checks,
      ..Default::default()
    })
    .expect("selected checks run");
}

#[test]
fn every_check_that_wants_system_ltx_shares_one_resolution() {
  let root: PathBuf = install("shared");
  let project: GamedataProject = open(root.clone());

  // Opening reads each config once for its includes and resolves nothing.
  let after_open: LtxReadCountersSnapshot = project.ltx_project.get_read_counters();

  assert_eq!(after_open.reads, 2);
  assert_eq!(after_open.parses, 2);
  assert_eq!(after_open.resolutions, 0);

  // Animations runs three verifiers that need `system.ltx`, and weapons needs it a fourth time.
  verify(
    &project,
    vec![GamedataVerificationType::Animations, GamedataVerificationType::Weapons],
  );

  let after_checks: LtxReadCountersSnapshot = project.ltx_project.get_read_counters();

  assert_eq!(
    after_checks.resolutions, 1,
    "four asking checks, one resolution between them"
  );
  assert_eq!(after_checks.reads, 2, "nothing was read a second time");
  assert_eq!(after_checks.parses, 2);

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn the_ltx_check_parses_each_config_once_and_reads_its_bytes_for_formatting() {
  let root: PathBuf = install("ltx_check");
  let project: GamedataProject = open(root.clone());

  verify(&project, vec![GamedataVerificationType::Ltx]);

  let counters: LtxReadCountersSnapshot = project.ltx_project.get_read_counters();

  // Two files, parsed once each on opening. The formatting pass reads each file's bytes again, to compare them with the
  // formatted text.
  assert_eq!(counters.resolutions, 1);
  assert_eq!(counters.parses, 2, "one parse per config");
  assert_eq!(
    counters.reads, 4,
    "one content read and one formatting-comparison read per config"
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn a_whole_sweep_parses_each_config_once() {
  let root: PathBuf = install("whole_sweep");
  let project: GamedataProject = open(root.clone());

  verify(
    &project,
    vec![
      GamedataVerificationType::Animations,
      GamedataVerificationType::Ltx,
      GamedataVerificationType::Sounds,
      GamedataVerificationType::Weapons,
      GamedataVerificationType::Environment,
    ],
  );

  let counters: LtxReadCountersSnapshot = project.ltx_project.get_read_counters();

  // Two files, parsed twice in total whatever checks ask for them. Only `system.ltx` is a root, so one resolution. The
  // extra reads are the formatting pass, one per file.
  assert_eq!(counters.parses, 2);
  assert_eq!(counters.resolutions, 1);
  assert_eq!(counters.reads, 4);

  xrf_fs::remove_dir_all(root).expect("cleanup");
}
