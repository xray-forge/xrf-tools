//! Tests which roots open as a project in each mount mode.

use std::path::PathBuf;

use xrf_testing::GeneratedResources;
use xrf_vfs::XrayMountMode;

use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_read_options::GamedataProjectReadOptions;

const FSGAME: &str = "\
;abbreviation   = recurs| notif | root      | add
$game_data$     = true  | true  | $fs_root$ | gamedata\\
";

fn options(root: PathBuf) -> GamedataProjectReadOptions {
  GamedataProjectReadOptions {
    root,
    ..Default::default()
  }
}

fn install(name: &str) -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir(&format!("gamedata_opening/{name}")).expect("installation root");
  let configs: PathBuf = root.join("gamedata").join("configs");

  xrf_fs::create_dir_all(&configs).expect("configs directory");
  xrf_fs::write(root.join("fsgame.ltx"), FSGAME).expect("fsgame written");
  xrf_fs::write(configs.join("system.ltx"), "[section]\nvalue = 1\n").expect("system.ltx written");

  root
}

#[test]
fn opens_an_installation_whose_configs_are_declared_by_fsgame() {
  let root: PathBuf = install("declared");

  let project: GamedataProject =
    GamedataProject::open_with_mode(XrayMountMode::Installation, &options(root.clone())).expect("installation opens");

  assert_eq!(project.root(), root, "output names the game directory, not a mount");
  assert_eq!(
    project
      .ltx_project
      .system_ltx()
      .expect("system.ltx reads")
      .ltx
      .get_from("section", "value"),
    Some("1"),
    "configs resolve through the declared mount"
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn auto_opens_an_installation_that_declares_itself() {
  let root: PathBuf = install("auto");

  let project: GamedataProject = GamedataProject::open(&options(root.clone())).expect("auto opens the installation");

  assert_eq!(project.collisions().len(), 0, "one mount, nothing shadowed");
  assert_eq!(
    project.ltx_project.system_ltx_path().expect("scoped path").as_str(),
    "configs\\system.ltx",
    "the config project is scoped to configs inside the game tree"
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn opens_when_an_ignore_hides_the_root_config() {
  // A project with ignored configs still opens, since some checks do not read them.
  let root: PathBuf = install("ignored_configs");
  let project: GamedataProject = GamedataProject::open(&GamedataProjectReadOptions {
    ignored: vec![String::from("configs")],
    root: root.clone(),
    ..Default::default()
  })
  .expect("the unfiltered project identity is valid");

  assert!(
    project.entries().is_empty(),
    "the filtered project still hides all config assets from checks"
  );

  let project = GamedataProject::open(&GamedataProjectReadOptions {
    ignored: vec![String::from("textures\\wip")],
    root: root.clone(),
    ..Default::default()
  });

  assert!(project.is_ok(), "an unrelated ignored prefix still opens");

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn refuses_a_directory_that_resolves_no_system_ltx() {
  let root: PathBuf = GeneratedResources::create_dir("gamedata_opening/empty").expect("installation root");

  xrf_fs::create_dir_all(root.join("configs")).expect("configs directory");

  let error = GamedataProject::open(&options(root.clone())).expect_err("nothing resolves system.ltx");

  assert!(
    error.to_string().contains("configs\\system.ltx"),
    "the refusal names what failed to resolve, got: {error}"
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn directory_mode_ignores_a_declaration_and_reads_the_path_itself() {
  // `Directory` never widens a path to the installation around it, and the installation root itself has no configs.
  let root: PathBuf = install("ignored");

  let error = GamedataProject::open_with_mode(XrayMountMode::Directory, &options(root.clone()))
    .expect_err("the installation root itself holds no configs");

  assert!(
    error.to_string().contains("configs\\system.ltx"),
    "the refusal names what failed to resolve, got: {error}"
  );

  xrf_fs::remove_dir_all(root).expect("cleanup");
}
