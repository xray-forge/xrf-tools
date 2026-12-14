//! The mounted tree's reads of a level's own files: its AI map as the bytes `levels\<name>\level.ai` holds, or none
//! for a level without one.

use std::path::PathBuf;

use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;

/// The bytes a map is written as, which no reader parses here.
const MAP: &[u8] = b"\x00\x01\x02 not a parsed map \xfe\xff";

/// The tree generated as `name` holding `files`, mounted.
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
