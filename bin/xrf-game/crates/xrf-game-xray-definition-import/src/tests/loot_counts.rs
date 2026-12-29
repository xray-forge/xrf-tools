use std::path::PathBuf;

use xrf_game_config::ConfigFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[ammo_5.45x39_fmj]
class = AMMO_S

[medkit]
class = S_FOOD

[bread]
class = S_FOOD
";

#[test]
fn writes_the_counts_of_stalker_as_the_default_and_what_the_others_count_otherwise_or_not_at_all() {
  let drops: ConfigFile = ConfigFile::parse(
    "drop_manager.ltx",
    "[item_count_0]\nammo_5.45x39_fmj = 12, 36\nmedkit = 1.0\nbread = 1\nammo_lost = 1\n[item_count_1]\n\
     ammo_5.45x39_fmj = 10, 30\nmedkit = 1\nbread = 1\nammo_lost = 1\n[item_count_3]\nmedkit = 0, 1\nbread = 1, 2, 3\n",
  )
  .expect("the config");
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles {
      drops: Some(drops),
      ..XrayConfigFiles::default()
    },
    None,
  )
  .expect("imported");
  let text: &str = import
    .files
    .iter()
    .find(|file| file.path == "items/loot_counts.ltx")
    .map(|file| file.text.as_str())
    .expect("the file");

  assert_eq!(
    text.replace("\r\n", "\n"),
    "[loot_counts.default]\ncounts.ammo_5_45x39_fmj = { min = 10, max = 30 }\ncounts.bread.min = 1\n\
     counts.medkit.min = 1\n\n[loot_counts.novice]\ncounts.ammo_5_45x39_fmj = { min = 12, max = 36 }\n\n\
     [loot_counts.veteran]\ncounts.ammo_5_45x39_fmj.min = 0\ncounts.bread.min = 0\ncounts.medkit.min = 0\n\n\
     [loot_counts.master]\ncounts.ammo_5_45x39_fmj.min = 0\ncounts.bread.min = 0\n\
     counts.medkit = { min = 0, max = 1 }\n"
  );
  assert_eq!(
    import
      .files
      .iter()
      .find(|file| file.path == "game/difficulties.ltx")
      .map(|file| file.text.replace("\r\n", "\n"))
      .as_deref(),
    Some(
      "[difficulty.gameplay]\ndefault = stalker\n\n[difficulty.gameplay.presets.novice]\ndeath_loot = novice\n\n\
       [difficulty.gameplay.presets.stalker]\ndeath_loot = default\n\n\
       [difficulty.gameplay.presets.veteran]\ndeath_loot = veteran\n\n\
       [difficulty.gameplay.presets.master]\ndeath_loot = master\n"
    )
  );
  assert_eq!(import.issues.count_failures(), 0, "{:?}", import.issues);

  let notes: Vec<String> = import
    .notes
    .iter()
    .filter(|note| note.section.starts_with("item_count_"))
    .map(ToString::to_string)
    .collect();

  assert_eq!(
    notes,
    [
      "[item_count_1] ammo_lost: is no item, so it is not counted",
      "[item_count_2]: is missing, so none drop at its difficulty",
      "[item_count_3] bread: '1, 2, 3' is neither one whole number nor two, so none drop",
    ]
  );
}

/// Imports the tree of `files`, written under `name`, as the names and texts of the files made or the error.
fn import_tree(name: &str, files: &[(&str, &str)]) -> Result<Vec<(String, String)>, String> {
  let root: PathBuf = GeneratedTree::fill(name, files).expect("the tree is written");
  let project: LtxProject = LtxProject::open_at_roots_opt(
    &XrayRoots::one(root, XrayMountMode::Auto),
    Some("configs"),
    LtxProjectOptions::default(),
  )
  .expect("the tree");

  XrayDefinitionImport::read_tree(
    &project,
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    None,
  )
  .map(|import| {
    import
      .files
      .into_iter()
      .map(|file| (file.path, file.text.replace("\r\n", "\n")))
      .collect()
  })
  .map_err(|error| error.to_string())
}

#[test]
fn reads_the_counts_of_a_tree_through_its_includes_and_parents_and_stops_at_what_does_not_read() {
  let find = |files: Vec<(String, String)>| -> Option<String> {
    files
      .into_iter()
      .find_map(|(path, text)| (path == "items/loot_counts.ltx").then_some(text))
  };
  let files: Vec<(String, String)> = import_tree(
    "definition-import/loot-counts",
    &[
      ("configs/managers/drop_manager.ltx", "#include \"drop\\counts.ltx\"\n"),
      (
        "configs/managers/drop/counts.ltx",
        "[item_count_0]\nmedkit = 1\nbread = 2\n[item_count_1]:item_count_0\n[item_count_2]:item_count_0\nbread = 1\n\
         [item_count_3]:item_count_0\n",
      ),
    ],
  )
  .expect("imported");

  assert_eq!(
    find(files).as_deref(),
    Some(
      "[loot_counts.default]\ncounts.bread.min = 2\ncounts.medkit.min = 1\n\n[loot_counts.veteran]\n\
       counts.bread.min = 1\n"
    )
  );

  let files: Vec<(String, String)> =
    import_tree("definition-import/loot-counts-none", &[("configs/other.ltx", "")]).expect("imported");

  assert!(
    !files
      .iter()
      .any(|(path, _)| path == "game/difficulties.ltx" || path == "items/loot_counts.ltx"),
    "no drops, so neither counts nor a difficulty: {files:?}"
  );

  let error: String = import_tree(
    "definition-import/loot-counts-broken",
    &[("configs/managers/drop_manager.ltx", "[item_count_1\nmedkit = 1\n")],
  )
  .expect_err("a broken file");

  assert!(error.contains("'managers\\drop_manager.ltx' does not read"), "{error}");
}
