use std::path::{Path, PathBuf};

use xrf_game_config::ConfigFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::xray_definition_import::XrayDefinitionImport;

fn open(root: &Path) -> LtxProject {
  LtxProject::open_at_roots_opt(
    &XrayRoots::one(root.to_path_buf(), XrayMountMode::Auto),
    Some("configs"),
    LtxProjectOptions::default(),
  )
  .expect("the tree")
}

#[test]
fn writes_a_flag_for_each_listed_info_portion_and_notes_what_giving_it_does_besides() {
  let root: PathBuf = GeneratedTree::fill(
    "definition-import/facts",
    &[
      (
        "configs/gameplay/info_zaton.xml",
        "<game_information_portions>\n<info_portion id=\"zat_robbed\"></info_portion>\n<info_portion \
         id=\"zat_paid\"><disable>zat_robbed</disable><dialog>zat_thanks</dialog></info_portion>\n<info_portion \
         id=\"Zat Lost\"></info_portion>\n<info_portion id=\"6\"></info_portion>\n</game_information_portions>\n",
      ),
      (
        "configs/gameplay/info_unlisted.xml",
        "<game_information_portions><info_portion id=\"unlisted\"></info_portion></game_information_portions>",
      ),
    ],
  )
  .expect("the tree is written");
  let system: ConfigFile =
    ConfigFile::parse("system.ltx", "[info_portions]\nfiles = info_zaton, info_absent\n").expect("the config");
  let import: XrayDefinitionImport = XrayDefinitionImport::read_tree(&open(&root), &system, None).expect("imported");

  assert!(import.issues.is_empty(), "{:?}", import.issues);
  assert_eq!(
    import
      .files
      .iter()
      .map(|file| file.path.as_str())
      .collect::<Vec<&str>>(),
    ["story/facts.ltx", "game/damage_types.ltx", "game/body_zones.ltx"]
  );
  assert_eq!(
    import.files[0].text.replace("\r\n", "\n"),
    "[fact.zat_robbed]\n\n[fact.zat_paid]\n"
  );
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[configs\\gameplay\\info_absent.xml]: 'info_absent' is listed in system.ltx, but the tree holds no such file",
      "[zat_paid] disable: giving it also takes away zat_robbed, and setting the fact does not",
      "[zat_paid] dialog: giving it also opens zat_thanks, and setting the fact does not",
      "[Zat Lost]: is left out: 'Zat Lost' is no name: write lowercase letters, digits, '_' and '-'",
      "[6]: is left out: a condition reads '6' as a word of its own or a number: name the fact otherwise",
    ]
  );
}

#[test]
fn refuses_a_spawn_when_the_list_of_what_a_new_game_takes_away_does_not_read() {
  let root: PathBuf = GeneratedTree::fill(
    "definition-import/unreadable-releases",
    &[("configs/plugins/new_game_setup.ltx", "[remove_objects\nbarrel\n")],
  )
  .expect("the tree is written");
  let system: ConfigFile = ConfigFile::parse("system.ltx", "").expect("the config");
  let error: String = XrayDefinitionImport::read_tree(&open(&root), &system, Some(Vec::new()))
    .expect_err("refused")
    .to_string();

  assert!(error.contains("plugins\\new_game_setup.ltx"), "{error}");
}
