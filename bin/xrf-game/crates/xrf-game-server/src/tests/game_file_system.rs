//! Reads of a level's AI map and of definition files from the mounted tree.

use std::path::PathBuf;

use xrf_definition::{DefinitionIssues, DefinitionLayer};
use xrf_game_state::GameDefinitions;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;

const MAP: &[u8] = b"\x00\x01\x02 not a parsed map \xfe\xff";

fn mount(name: &str, files: &[(&str, &[u8])]) -> GameFileSystem {
  let root: PathBuf = GeneratedTree::fill(&format!("game/file-system-{name}"), files).expect("the tree is written");

  GameFileSystem::mount(&root).expect("the tree mounts")
}

#[test]
fn reads_no_ai_map_for_a_level_without_one() {
  let tree: GameFileSystem = mount("no-ai-map", &[("levels/first/level.cform", b"form")]);

  assert_eq!(tree.read_ai_map("first").expect("the tree reads"), None);
}

#[test]
fn reads_a_levels_ai_map_as_the_bytes_its_file_holds() {
  let tree: GameFileSystem = mount(
    "ai-map",
    &[
      ("levels/first/level.ai", MAP),
      ("levels/second/level.ai", b"another map"),
    ],
  );

  assert_eq!(tree.read_ai_map("first").expect("the tree reads"), Some(MAP.to_vec()));
}

#[test]
fn reads_the_definitions_of_a_level_the_sounds_and_the_models_apart_from_the_games_own() {
  let list = |layer: DefinitionLayer| -> Vec<String> {
    let mut paths: Vec<String> = layer.files.into_iter().map(|file| file.path).collect();

    paths.sort();
    paths
  };
  let tree: GameFileSystem = mount(
    "level-definitions",
    &[
      ("definitions/items.ltx", b""),
      ("definitions/items/food.ltx", b""),
      ("definitions/levels/shore.ltx", b""),
      ("definitions/levels/shore/camps/mine.ltx", b""),
      ("definitions/levels/shore/patrols.ltx", b""),
      ("definitions/models/weapons/ak74.ltx", b""),
      ("definitions/sounds/presets.ltx", b""),
      ("definitions/sounds/weapons/ak74.ltx", b""),
    ],
  );

  assert_eq!(
    list(tree.read_sound_definitions().expect("the tree reads")),
    [
      "definitions\\sounds\\presets.ltx",
      "definitions\\sounds\\weapons\\ak74.ltx"
    ]
  );
  assert_eq!(
    list(
      tree
        .read_model_definitions(&mut DefinitionIssues::default())
        .expect("the tree reads")
    ),
    ["definitions\\models\\weapons\\ak74.ltx"]
  );
  assert_eq!(
    list(tree.read_definitions().expect("the tree reads")),
    [
      "definitions\\items.ltx",
      "definitions\\items\\food.ltx",
      "definitions\\levels\\shore.ltx"
    ]
  );
  assert_eq!(
    list(tree.read_level_definitions("shore").expect("the tree reads")),
    [
      "definitions\\levels\\shore\\camps\\mine.ltx",
      "definitions\\levels\\shore\\patrols.ltx"
    ]
  );
  assert!(list(tree.read_level_definitions("hilltop").expect("the tree reads")).is_empty());
}

#[test]
fn tells_of_level_definitions_that_no_level_is_declared_for() {
  let tree: GameFileSystem = mount(
    "unread-levels",
    &[
      ("definitions/levels/shoer/patrols.ltx", b""),
      ("definitions/levels/shore/patrols.ltx", b""),
    ],
  );
  let definitions: GameDefinitions = read_definitions("[level.shore]\n");

  assert_eq!(
    tree.list_unread_levels(&definitions.levels).expect("the tree reads"),
    ["definitions\\levels\\shoer is left out: no definition declares the level 'shoer'; did you mean 'shore'?"]
  );
}
