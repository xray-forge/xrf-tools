//! Reads of a level's AI map from the mounted tree.

use std::path::PathBuf;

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
