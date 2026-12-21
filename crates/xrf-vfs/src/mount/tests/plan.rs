use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::{GeneratedResources, GeneratedTree, HostFilesystem};

use crate::mount::{FsgameFile, XrayMountMode, XrayMountPlan, XrayRoots};
use crate::search::{XraySearch, XraySearchPath, XraySearchPlan};
use crate::source::XraySourceKind;
use crate::vfs::XrayVfs;

/// The alias order a real `fsgame.ltx` uses: archives declared before gamedata, which is what makes loose files win.
const FSGAME: &str = "\
;abbreviation       = recurs| notif | root        | add
$app_data_root$     = true  | false | $fs_root$   | appdata\\
$arch_dir$          = false | false | $fs_root$   | db\\
$arch_dir_textures$ = false | false | $arch_dir$  | textures\\
$game_data$         = true  | true  | $fs_root$   | gamedata\\
$game_meshes$       = true  | true  | $game_data$ | meshes\\
";

/// One archive alias, declared the way the extended tree declares `$arch_dir$`: the volumes the directory itself holds.
const ARCH_DIR_FSGAME: &str = "\
$arch_dir$  = false | false | $fs_root$ | db\\
$game_data$ = true  | true  | $fs_root$ | gamedata\\
";

/// The same alias asking the engine to descend, which is what `recurs = true` means to `Recurse`.
const RECURSIVE_ARCH_DIR_FSGAME: &str = "\
$arch_dir$  = true | false | $fs_root$ | db\\
$game_data$ = true | true  | $fs_root$ | gamedata\\
";

/// Call of Prypiat Enhanced Edition's `fsgame_cop.ltx`, trimmed: its engine declares `$fs_root$` and `$app_data_root$`.
const ENHANCED_EDITION_FSGAME: &str = "\
$arch_dir$              = false| false| $fs_root$
$arch_dir_levels$       = false| false| $arch_dir$|         levels\\
$arch_dir_resources$    = false| false| $arch_dir$|         resources\\
$game_data$   \t\t= false|\ttrue|\t$fs_root$|\t\t\tgamedata\\
$game_textures$    \t= true|\t\ttrue|\t$game_data$|\t\ttextures\\
$logs$      \t\t= true|\t\tfalse|\t$app_data_root$|\tlogs\\
";

/// Builds an installation on disk, since a plan is decided by what is actually there.
///
/// `files` are paths relative to the installation, so a caller writes `db\\textures\\textures.db0` to place a volume.
fn install(name: &str, files: &[&str]) -> PathBuf {
  install_with(name, FSGAME, files)
}

fn install_with(name: &str, fsgame: &str, files: &[&str]) -> PathBuf {
  install_named(name, "fsgame.ltx", fsgame, files)
}

/// An installation declaring its layout under `file_name`, as an Enhanced Edition does under its game's own name.
fn install_named(name: &str, file_name: &str, fsgame: &str, files: &[&str]) -> PathBuf {
  let root: PathBuf =
    GeneratedTree::fill_with(&format!("xray_mount_plan/{name}"), files, "payload").expect("install root");

  xrf_fs::write(root.join(file_name), fsgame).expect("fsgame written");

  root
}

/// The mirror of `install`: a path written the way fsgame writes it, rebuilt with this platform's separator.
fn declared(path: &str) -> PathBuf {
  path.split('\\').collect()
}

fn plan(name: &str, files: &[&str]) -> XrayMountPlan {
  let root: PathBuf = install(name, files);

  XrayMountPlan::from_fsgame(&root).expect("fsgame plans")
}

/// Archive mount paths relative to the installation, so an assertion names what was declared rather than a scratch
/// path.
fn archive_paths<'plan>(plan: &'plan XrayMountPlan, root: &Path) -> Vec<&'plan Path> {
  plan
    .get_mounts()
    .iter()
    .filter(|mount| mount.kind == XraySourceKind::Archive)
    .map(|mount| {
      mount
        .path
        .strip_prefix(root)
        .expect("mount sits inside the installation")
    })
    .collect()
}

#[test]
fn plans_gamedata_ahead_of_archives() {
  // The gate for this whole layer: fsgame declares db before gamedata, so the plan must reverse that. Getting it
  // backwards would make every archived file shadow the loose one that is supposed to override it.
  let plan: XrayMountPlan = plan(
    "ordering",
    &["db\\textures\\textures.db0", "gamedata\\textures\\wpn\\wpn_ak74.dds"],
  );

  let origins: Vec<&str> = plan.get_mounts().iter().map(|it| it.origin.as_str()).collect();

  assert_eq!(origins, vec!["$game_data$", "$arch_dir_textures$"]);
  assert_eq!(plan.get_mounts()[0].kind, XraySourceKind::Directory);
  assert_eq!(plan.get_mounts()[1].kind, XraySourceKind::Archive);
}

#[test]
fn plans_a_directory_of_volumes_as_an_archive() {
  let plan: XrayMountPlan = plan("volumes", &["db\\textures\\textures.db0", "db\\textures\\textures.db1"]);

  assert_eq!(plan.len(), 1);
  assert_eq!(plan.get_mounts()[0].kind, XraySourceKind::Archive);
  assert!(plan.get_mounts()[0].path.ends_with("textures"));
}

#[test]
fn a_declaration_reads_its_volumes_as_deep_as_its_recurs_column_says() {
  // The first fsgame column decides whether `Recurse` descends, and `ProcessOne` archives any `.db*` file it reaches.
  // The extended tree declares `$arch_dir$` non-recursively, so a subdirectory volume belongs to whichever alias
  // declares it - but an installation asking for recursion must get the deeper volumes from the one alias.
  let volumes: [&str; 2] = ["db\\files.db0", "db\\textures\\textures.db0"];

  let shallow_root: PathBuf = install_with("recurs_false", ARCH_DIR_FSGAME, &volumes);
  let deep_root: PathBuf = install_with("recurs_true", RECURSIVE_ARCH_DIR_FSGAME, &volumes);

  let shallow: XrayMountPlan = XrayMountPlan::from_fsgame(&shallow_root).expect("fsgame plans");
  let deep: XrayMountPlan = XrayMountPlan::from_fsgame(&deep_root).expect("fsgame plans");

  assert_eq!(
    archive_paths(&shallow, &shallow_root),
    vec![declared("db")],
    "a non-recursive alias is one mount over the directory it names"
  );

  // Reversed into search order, so the entry the merged name table would name is the one that answers.
  assert_eq!(
    archive_paths(&deep, &deep_root),
    vec![declared("db\\textures\\textures.db0"), declared("db\\files.db0")]
  );
  assert!(
    deep
      .get_mounts()
      .iter()
      .all(|mount| mount.origin == "$arch_dir$" || mount.origin == "$game_data$")
  );
}

#[test]
fn a_recursive_declaration_reaches_volumes_only_its_subdirectories_hold() {
  // `Recurse` descends whether or not the declared directory holds a volume itself, so a `db\` whose volumes all sit a
  // level down is mounted the same as one holding a volume at its top.
  let volumes: [&str; 1] = ["db\\configs\\configs.db0"];

  let deep_root: PathBuf = install_with("nested_only_recurs_true", RECURSIVE_ARCH_DIR_FSGAME, &volumes);
  let shallow_root: PathBuf = install_with("nested_only_recurs_false", ARCH_DIR_FSGAME, &volumes);

  assert_eq!(
    archive_paths(
      &XrayMountPlan::from_fsgame(&deep_root).expect("fsgame plans"),
      &deep_root
    ),
    vec![declared("db\\configs\\configs.db0")]
  );
  assert!(
    archive_paths(
      &XrayMountPlan::from_fsgame(&shallow_root).expect("fsgame plans"),
      &shallow_root
    )
    .is_empty(),
    "a non-recursive alias still reads only the directory it names"
  );
}

#[test]
fn a_recursive_declaration_it_cannot_walk_is_planned_for_its_open_to_report() {
  // `$app_data_root$` is recursive and outside gamedata, so it is walked for volumes. A subtree it cannot list is the
  // unreadable case one level down: planned as one archive, whose open fails and is recorded, rather than costing the
  // rest of the installation.
  let root: PathBuf = install(
    "unwalkable",
    &["appdata\\locked\\save.sav", "gamedata\\configs\\system.ltx"],
  );
  let locked: PathBuf = root.join("appdata").join("locked");

  if !HostFilesystem::deny_listing(&locked) {
    return;
  }

  let plan: XrfResult<XrayMountPlan> = XrayMountPlan::from_fsgame(&root);

  HostFilesystem::allow_listing(&locked);

  let plan: XrayMountPlan = plan.expect("the installation still plans");

  assert_eq!(archive_paths(&plan, &root), vec![declared("appdata")]);
}

#[test]
fn a_recursive_declaration_inside_gamedata_is_not_walked_for_volumes() {
  // `$game_meshes$` is recursive and lies inside gamedata, whose own mount reads its loose files; walking every such
  // subtree for volumes would cost a full gamedata walk on every mount.
  let plan: XrayMountPlan = plan("gamedata_recursive", &["gamedata\\meshes\\nested\\meshes.db0"]);

  assert!(
    plan
      .get_mounts()
      .iter()
      .all(|mount| mount.kind == XraySourceKind::Directory)
  );
}

#[test]
fn plans_xdb_volumes_the_engine_mounts_just_the_same() {
  // The detection rule belongs to `xrf-archive`; a second copy here had drifted to `.db*` only, so a directory of
  // `.xdb` volumes planned as no archive at all and its assets simply never resolved.
  let plan: XrayMountPlan = plan("xdb_volumes", &["db\\textures\\textures.xdb0"]);

  assert_eq!(plan.len(), 1);
  assert_eq!(plan.get_mounts()[0].kind, XraySourceKind::Archive);
}

#[test]
fn leaves_output_directories_out_of_the_plan() {
  // appdata holds saves and screenshots. Mounting it as an asset source would put them in the same table as textures.
  let plan: XrayMountPlan = plan(
    "outputs",
    &["appdata\\savedgames\\quicksave.sav", "gamedata\\configs\\system.ltx"],
  );

  let origins: Vec<&str> = plan.get_mounts().iter().map(|it| it.origin.as_str()).collect();

  assert_eq!(origins, vec!["$game_data$"]);
}

#[test]
fn plans_gamedata_once_rather_than_once_per_subdirectory_alias() {
  // `$game_meshes$` resolves inside gamedata. Mounting both would register every mesh twice, as `meshes\x.ogf` and
  // again as `x.ogf`.
  let plan: XrayMountPlan = plan("subdirectories", &["gamedata\\meshes\\wpn.ogf"]);

  assert_eq!(plan.len(), 1);
  assert!(plan.get_mounts()[0].path.ends_with("gamedata"));
}

#[test]
fn plans_an_empty_gamedata_because_it_is_still_where_an_override_would_go() {
  // The extended tree ships exactly this: everything in volumes and an empty gamedata. Treating the emptiness as "not a
  // source" left a writable scope with no mounts at all, so an override had nowhere to land.
  let root: PathBuf = install("empty_gamedata", &["db\\textures\\textures.db0"]);

  xrf_fs::create_dir_all(root.join("gamedata")).expect("empty gamedata directory");

  let plan: XrayMountPlan = XrayMountPlan::from_fsgame(&root).expect("fsgame plans");

  let origins: Vec<&str> = plan.get_mounts().iter().map(|it| it.origin.as_str()).collect();

  assert_eq!(origins, vec!["$game_data$", "$arch_dir_textures$"]);
  assert_eq!(plan.get_mounts()[0].kind, XraySourceKind::Directory);
}

#[test]
fn skips_a_declared_directory_that_is_not_there() {
  let plan: XrayMountPlan = plan("absent", &["gamedata\\configs\\system.ltx"]);

  assert_eq!(plan.len(), 1, "db was never created, so nothing plans for it");
}

#[test]
fn plans_a_bare_root_without_any_fsgame() {
  let plan: XrayMountPlan = XrayMountPlan::root("C:\\gamedata").expect("root plans");

  assert_eq!(plan.len(), 1);
  assert_eq!(plan.get_mounts()[0].base, "");
  assert_eq!(plan.get_mounts()[0].kind, XraySourceKind::Directory);
  assert_eq!(plan.get_mounts()[0].origin, "root");
}

#[test]
fn plans_the_root_implied_by_an_asset_and_nothing_when_there_is_none() {
  let root: PathBuf = GeneratedResources::create_dir("xray_mount_plan/implied").expect("implied root");

  xrf_fs::create_dir_all(root.join("meshes/dynamics")).expect("meshes directory");
  xrf_fs::create_dir_all(root.join("textures")).expect("textures directory");

  let implied: XrayMountPlan = XrayMountPlan::implied(root.join("meshes/dynamics/wpn.ogf")).expect("implied plans");

  assert_eq!(implied.get_mounts()[0].path, root);
  assert!(
    XrayMountPlan::implied(Path::new("C:\\nowhere\\wpn.ogf"))
      .expect("implied plans")
      .is_empty(),
    "a guess that finds nothing plans nothing rather than guessing anyway"
  );
}

#[test]
fn reports_an_installation_with_no_fsgame_as_an_error_rather_than_an_empty_plan() {
  let root: PathBuf = GeneratedResources::create_dir("xray_mount_plan/no_fsgame").expect("root");

  assert!(XrayMountPlan::from_fsgame(&root).is_err());
}

#[test]
fn an_installation_holds_archives_of_one_format_across_every_directory_it_declares() {
  let mixed: PathBuf = install("mixed_formats", &["db\\base.db0", "db\\textures\\textures.xrfdb"]);
  let error: String = XrayMountPlan::from_fsgame(&mixed)
    .expect_err("two formats are one set")
    .to_string();

  assert!(
    error.contains("base.db0") && error.contains("textures.xrfdb"),
    "{error}"
  );

  // Roots a caller lists side by side are ranked by that list, so each is judged on its own.
  let packed: PathBuf = install("packed_anew", &["db\\base.xrfdb"]);
  let original: PathBuf = install("packed_originally", &["db\\base.db0"]);
  let layered: XrfResult<XraySearchPlan> = XraySearchPlan::new()
    .with_root("packed", &packed)
    .and_then(|plan| plan.with_root("original", &original));

  assert_eq!(layered.expect("the roots plan").count_sources(), 2);
}

#[test]
fn plans_an_enhanced_edition_from_the_fsgame_named_for_its_game() {
  let root: PathBuf = install_named(
    "enhanced_edition",
    "fsgame_cop.ltx",
    ENHANCED_EDITION_FSGAME,
    &[
      "levels\\levels.db0",
      "resources\\configs.db",
      "gamedata\\textures\\act\\act_arm_1.dds",
    ],
  );

  for mode in [XrayMountMode::Auto, XrayMountMode::Installation] {
    let plan: XrayMountPlan = mode.plan(&root).expect("installation plans");
    let origins: Vec<&str> = plan.get_mounts().iter().map(|it| it.origin.as_str()).collect();

    assert_eq!(
      origins,
      vec!["$game_data$", "$arch_dir_resources$", "$arch_dir_levels$"],
      "{mode} plans from fsgame_cop.ltx"
    );
  }

  let containing: XrayMountPlan = XrayMountMode::ContainingInstallation
    .plan(root.join("gamedata").join("textures"))
    .expect("containing installation plans");

  assert_eq!(containing.get_mounts()[0].path, root.join("gamedata"));
}

#[test]
fn reads_an_installation_whose_gamedata_is_declared_by_absolute_path() {
  // The engine's locator takes a root column naming no alias as the directory it spells, so this layout mounts the
  // same gamedata `$fs_root$| gamedata\` would.
  let root: PathBuf = install("absolute_gamedata", &["gamedata\\configs\\system.ltx"]);
  let gamedata: PathBuf = root.join("gamedata");

  xrf_fs::write(
    root.join("fsgame.ltx"),
    format!(
      "$game_data$ = true | true | {}\n",
      gamedata.to_str().expect("a Unicode scratch path")
    ),
  )
  .expect("fsgame rewritten");

  let search: XraySearch = XraySearchPlan::new()
    .with_root_mode("game", &root, XrayMountMode::Installation)
    .expect("the installation plans")
    .open()
    .expect("the installation opens");

  assert_eq!(
    search.read("configs\\system.ltx").expect("the config reads"),
    b"payload"
  );
  assert_eq!(search.get_vfs().get_mounts()[0].get_origin(), Some("$game_data$"));
}

#[test]
fn plans_from_an_already_parsed_fsgame() {
  let root: PathBuf = install("parsed", &["gamedata\\configs\\system.ltx"]);
  let fsgame: FsgameFile = FsgameFile::read(&root).expect("fsgame reads");

  assert_eq!(XrayMountPlan::from_fsgame_file(&fsgame).expect("plans").len(), 1);
}

#[test]
fn a_mounted_plan_names_each_source_by_the_alias_that_declared_it() {
  let root: PathBuf = install(
    "naming",
    &["db\\textures\\textures.db0", "gamedata\\configs\\system.ltx"],
  );

  let mut vfs: XrayVfs = XrayVfs::new();
  let search_paths: Vec<XraySearchPath> = XrayRoots::one(root, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan")
    .mount_into(&mut vfs)
    .expect("roots mount");

  let search: XraySearch = XraySearch::new(vfs).with_search_paths(search_paths);

  assert_eq!(
    search
      .list_sources()
      .iter()
      .map(|source| source.mount.get_origin())
      .collect::<Vec<Option<&str>>>(),
    [Some("$game_data$")],
    "a searched source says which declaration put it there, not only where it is"
  );

  // The fixture writes a text file where a volume belongs, which is the one way a declared source is named by the plan
  // and then cannot be opened.
  assert_eq!(
    search
      .list_skipped_sources()
      .iter()
      .map(|skipped| skipped.origin.as_str())
      .collect::<Vec<&str>>(),
    ["$arch_dir_textures$"],
    "a source the plan named but could not open is reported rather than silently absent"
  );
}

#[test]
fn a_loose_directory_is_reused_whatever_data_root_planned_it() {
  // The data root decides what an archive answers for; a loose directory indexes the same tree under either one.
  let root: PathBuf = install_with(
    "loose_reuse",
    "$game_data$ = true | true | $fs_root$ | data\\\n",
    &["data\\configs\\system.ltx"],
  );

  let mut vfs: XrayVfs = XrayVfs::new();

  for roots in [
    XrayRoots::one(root.clone(), XrayMountMode::Installation),
    XrayRoots::one(root.join("data"), XrayMountMode::Auto),
  ] {
    roots
      .to_search_plan()
      .expect("roots plan")
      .mount_into(&mut vfs)
      .expect("roots mount");
  }

  assert_eq!(vfs.get_mounts().len(), 1, "one index of the data directory");
}

#[test]
fn a_source_that_failed_to_open_is_settled_rather_than_retried() {
  let root: PathBuf = install(
    "settled_failure",
    &["db\\textures\\textures.db0", "gamedata\\configs\\system.ltx"],
  );
  let plan: XraySearchPlan = XrayRoots::one(root, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan");

  let mut vfs: XrayVfs = XrayVfs::new();

  assert_eq!(
    plan.find_mounted(&vfs),
    None,
    "nothing is settled before the first mount"
  );

  let search_paths: Vec<XraySearchPath> = plan.mount_into(&mut vfs).expect("roots mount");

  assert_eq!(
    plan.find_mounted(&vfs),
    Some(search_paths.clone()),
    "a recorded failure settles the plan, so a later search is found under a read"
  );

  // A second mount of the same plan must neither try the broken volume again nor record it twice.
  assert_eq!(plan.mount_into(&mut vfs).expect("roots mount again"), search_paths);
  assert_eq!(vfs.get_skipped_mounts().len(), 1);
  assert_eq!(
    XraySearch::new(vfs)
      .with_search_paths(search_paths)
      .list_skipped_sources()
      .len(),
    1,
    "the search_path still reports what it could not open"
  );
}

#[test]
fn a_forgotten_failure_is_tried_again() {
  let root: PathBuf = install(
    "forgotten_failure",
    &["db\\textures\\textures.db0", "gamedata\\configs\\system.ltx"],
  );
  let plan: XraySearchPlan = XrayRoots::one(root, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan");

  let mut vfs: XrayVfs = XrayVfs::new();

  plan.mount_into(&mut vfs).expect("roots mount");
  plan.forget_skipped_in(&mut vfs);

  assert!(vfs.get_skipped_mounts().is_empty());
  assert_eq!(plan.find_mounted(&vfs), None, "a forgotten failure is unsettled again");

  plan.mount_into(&mut vfs).expect("roots mount again");

  assert_eq!(
    vfs.get_skipped_mounts().len(),
    1,
    "the retry fails and is recorded once more"
  );
}

// Trying one set of roots again is no reason to try another's: its failures stay settled for every read of it.
#[test]
fn forgets_the_failures_of_the_plan_it_is_asked_about_alone() {
  let retried: PathBuf = install(
    "forgotten_retried",
    &["db\\textures\\textures.db0", "gamedata\\configs\\system.ltx"],
  );
  let settled: PathBuf = install(
    "forgotten_settled",
    &["db\\textures\\textures.db0", "gamedata\\configs\\game.ltx"],
  );
  let retried_plan: XraySearchPlan = XrayRoots::one(retried, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan");
  let settled_plan: XraySearchPlan = XrayRoots::one(settled, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan");

  let mut vfs: XrayVfs = XrayVfs::new();

  retried_plan.mount_into(&mut vfs).expect("roots mount");

  let settled_steps: Vec<XraySearchPath> = settled_plan.mount_into(&mut vfs).expect("roots mount");

  retried_plan.forget_skipped_in(&mut vfs);

  assert_eq!(retried_plan.find_mounted(&vfs), None, "its own failure is unsettled");
  assert_eq!(
    settled_plan.find_mounted(&vfs),
    Some(settled_steps),
    "the other plan's is kept, and still reported"
  );
  assert_eq!(vfs.get_skipped_mounts().len(), 1);
}

// A fork is what mounts copy-on-write: the snapshot it came from keeps serving reads unchanged while it mounts more.
#[test]
fn a_fork_mounts_more_without_changing_the_world_it_came_from() {
  let first: PathBuf = install("fork_first", &["gamedata\\configs\\system.ltx"]);
  let second: PathBuf = install(
    "fork_second",
    &["db\\textures\\textures.db0", "gamedata\\configs\\game.ltx"],
  );
  let first_plan: XraySearchPlan = XrayRoots::one(first, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan");
  let second_plan: XraySearchPlan = XrayRoots::one(second, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan");

  let mut original: XrayVfs = XrayVfs::new();
  let search_paths: Vec<XraySearchPath> = first_plan.mount_into(&mut original).expect("roots mount");
  let mut fork: XrayVfs = original.fork();

  assert_eq!(
    first_plan.find_mounted(&fork),
    Some(search_paths),
    "a fork holds every mount it came from"
  );

  second_plan.mount_into(&mut fork).expect("roots mount into the fork");

  assert_eq!(
    second_plan.find_mounted(&original),
    None,
    "the original holds none of the fork's mounts"
  );
  assert!(original.get_skipped_mounts().is_empty());
  assert!(second_plan.find_mounted(&fork).is_some());
  assert_eq!(
    fork.get_skipped_mounts().len(),
    1,
    "its own failure, settled in it alone"
  );
  assert_eq!(
    fork.fork().get_skipped_mounts().len(),
    1,
    "and carried on into a fork of it"
  );
}

#[test]
fn a_search_lists_what_sits_directly_inside_a_directory() {
  let root: PathBuf = install(
    "children",
    &[
      "gamedata\\levels\\zaton\\level",
      "gamedata\\levels\\zaton\\level.geom",
      "gamedata\\levels\\jupiter\\level",
      "gamedata\\levels\\lmaps\\lmap#0.dds",
      "gamedata\\configs\\system.ltx",
    ],
  );

  let mut vfs: XrayVfs = XrayVfs::new();
  let search_paths: Vec<XraySearchPath> = XrayRoots::one(root, XrayMountMode::Installation)
    .to_search_plan()
    .expect("roots plan")
    .mount_into(&mut vfs)
    .expect("roots mount");

  let search: XraySearch = XraySearch::new(vfs).with_search_paths(search_paths);
  let listing: crate::search::XrayDirectoryListing = search.list_children("levels").expect("levels listed");

  assert_eq!(
    listing.directories,
    ["jupiter", "lmaps", "zaton"],
    "every directory under levels, sorted, whether or not it is a level"
  );
  assert!(listing.files.is_empty(), "levels holds directories rather than files");

  // What tells a level from a directory of lightmaps is the bundle, which is why a caller asks for it by name.
  assert!(search.find("levels\\zaton\\level").expect("zaton resolves").is_some());
  assert!(search.find("levels\\lmaps\\level").expect("lmaps resolves").is_none());
}
